//! Real replacement choices and the deterministic part of a projected life gain.
use super::ability_world::CharacteristicWorld;
use super::*;
use crate::cards::{ChoiceColor, StaticAbilityFragment};

pub(super) enum ExchangedStat {
    Power,
    Toughness,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum LifeGainReplacement {
    Add(u16),
    Double,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl LifeGainReplacement {
    fn apply(self, amount: i128) -> i128 {
        match self {
            Self::Add(extra) => amount.checked_add(i128::from(extra)),
            Self::Double => amount.checked_mul(2),
        }
        .capacity("life gain replacement exhausted")
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct LifeGainReplacementEffect {
    pub source: ObjectRef,
    pub source_card: Card,
    pub ability: u16,
    pub replacement: LifeGainReplacement,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LifeGainReplacementChoice {
    pub player: Player,
    pub amount: i128,
    pub effects: Vec<LifeGainReplacementEffect>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn can_double(card: Card) -> bool {
    card.static_fragments()
        .any(|fragment| matches!(fragment, StaticAbilityFragment::LifeGainDouble))
}

/// Both targets have been revalidated at resolution. A one-target remainder
/// cannot supply either half of the exchange.
pub(super) fn exchange_players(item: &SpellView, group: u16) -> Option<(Player, Player)> {
    let mut players = item.targets.iter().filter_map(|bound| {
        if bound.group == group
            && let Target::Player(player) = bound.target
        {
            Some(player)
        } else {
            None
        }
    });
    let first = players.next()?;
    let second = players.next()?;
    (first != second && players.next().is_none()).then_some((first, second))
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn replacements<W: CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
) -> Option<Vec<LifeGainReplacementEffect>> {
    let state = &world.game().state;
    let recipient = &state.players[player.index()];
    if recipient.cannot_gain_life_for_game || recipient.cannot_gain_life_until_cleanup {
        return None;
    }
    let query = characteristic_query::CharacteristicQuery::in_world(world);
    let mut effects = Vec::new();
    for &id in world.static_sources() {
        let source = world.object(id);
        if source.zone != Zone::Battlefield {
            continue;
        }
        let card = world.definition(id);
        for (ability, fragment) in card.static_fragments().enumerate() {
            let available = || {
                query.continuous_fragment_available(id, |candidate| {
                    std::ptr::eq(candidate, fragment)
                })
            };
            let replacement = match *fragment {
                StaticAbilityFragment::CantGainLife if available() => return None,
                StaticAbilityFragment::OpponentsCantGainLife
                    if source.controller != player && available() =>
                {
                    return None;
                }
                StaticAbilityFragment::EnchantedPlayerCantGainLife
                    if source.attached_to_player == Some(player) && available() =>
                {
                    return None;
                }
                StaticAbilityFragment::LifeGainAdditional(extra)
                    if source.controller == player && available() =>
                {
                    LifeGainReplacement::Add(extra)
                }
                StaticAbilityFragment::LifeGainDouble
                    if source.controller == player && available() =>
                {
                    LifeGainReplacement::Double
                }
                _ => continue,
            };
            effects.push(LifeGainReplacementEffect {
                source: world.reference(id),
                source_card: card,
                ability: u16::try_from(ability).capacity("life gain replacement index exhausted"),
                replacement,
            });
        }
    }
    Some(effects)
}

/// A projection must be independent of the affected player's order.
/// All doublings commute, as do all additions. Mixed effects need the
/// real choice, even if one order would make a later cost payable.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn projected_gain<W: CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
    base: i128,
) -> Option<i128> {
    if base <= 0 {
        return Some(0);
    }
    let Some(effects) = replacements(world, player) else {
        return Some(0);
    };
    let mut amount = base;
    let mut doubles = false;
    let mut additions = false;
    for effect in effects {
        match effect.replacement {
            LifeGainReplacement::Double => {
                doubles = true;
                amount = amount.checked_mul(2)?;
            }
            LifeGainReplacement::Add(n) => {
                additions |= n != 0;
                amount = amount.checked_add(i128::from(n))?;
            }
        }
        if doubles && additions {
            return None;
        }
    }
    Some(amount)
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    /// CR 119.5: an effect that sets life produces an ordinary gain or loss.
    pub(super) fn set_player_life(&mut self, player: Player, total: i128) {
        let life = self.state.players[player.index()].life;
        match life.cmp(&total) {
            std::cmp::Ordering::Less => {
                let gain = total
                    .checked_sub(life)
                    .capacity("life gain amount exhausted");
                self.gain_life(player, gain);
            }
            std::cmp::Ordering::Greater => {
                let loss = life
                    .checked_sub(total)
                    .capacity("life loss amount exhausted");
                self.lose_life(player, loss);
            }
            std::cmp::Ordering::Equal => {}
        }
    }

    /// Use the same prohibition and available effects for optional choices and real gains.
    pub(super) fn can_gain_life(&self, player: Player) -> bool {
        replacements(self, player).is_some()
    }
    pub(super) fn may_exchange_life_totals(&self, first: Player, second: Player) -> bool {
        let first_life = self.state.players[first.index()].life;
        let second_life = self.state.players[second.index()].life;
        match first_life.cmp(&second_life) {
            std::cmp::Ordering::Less => self.can_gain_life(first),
            std::cmp::Ordering::Greater => self.can_gain_life(second),
            std::cmp::Ordering::Equal => true,
        }
    }

    pub(super) fn exchange_life_totals(
        &mut self,
        controller: Player,
        target: Player,
        draw_controller_loss: bool,
    ) {
        let controller_life = self.state.players[controller.index()].life;
        let target_life = self.state.players[target.index()].life;
        let (loser, gainer, high, low) = match controller_life.cmp(&target_life) {
            std::cmp::Ordering::Greater => (controller, target, controller_life, target_life),
            std::cmp::Ordering::Less => (target, controller, target_life, controller_life),
            std::cmp::Ordering::Equal => return,
        };
        let loss = high
            .checked_sub(low)
            .capacity("life exchange amount exhausted");
        // Resolve all replacement decisions against the pre-exchange state.
        // A prohibited gain makes the entire exchange impossible (CR 701.12).
        let gain = self.plan_life_gain(gainer, loss);
        if gain == 0 {
            return;
        }
        let plan = self.plan_life_loss(loser, loss, 0);
        let actual_loss = plan.lost;
        let mut first = [false; 2];
        first[loser.index()] = self.commit_loss_plan(loser, &plan);
        self.commit_life_gain(gainer, gain);
        let mut plans = [
            life_loss::LossPlan::default(),
            life_loss::LossPlan::default(),
        ];
        plans[loser.index()] = plan;
        self.observe_loss_plans(&plans, first);

        if loser == controller && draw_controller_loss {
            self.draw_many(controller, actual_loss as u128);
        }
    }

    pub(super) fn exchange_life_with_source_stat(
        &mut self,
        item: &SpellView,
        player: Player,
        exchanged: ExchangedStat,
    ) {
        let Some(source) = item.source.filter(|source| {
            self.on_battlefield(source.id)
                && self.object_ref(source.id) == source.object
                && self.is_creature(source.id)
        }) else {
            return;
        };
        let life = self.state.players[player.index()].life;
        let stats = self.stats(source.id);
        let (value, base_power, base_toughness) = match exchanged {
            ExchangedStat::Power => (stats.power, Some(life), None),
            ExchangedStat::Toughness => (stats.toughness, None, Some(life)),
        };
        let gain = if value > life {
            if !self.can_gain_life(player) {
                return;
            }
            self.plan_life_gain(
                player,
                value
                    .checked_sub(life)
                    .capacity("life exchange gain exhausted"),
            )
        } else {
            0
        };
        let loss = (life > value).then(|| {
            let amount = life
                .checked_sub(value)
                .capacity("life exchange loss exhausted");
            self.plan_life_loss(player, amount, 0)
        });

        self.set_permanent_base_stats(item, Subject::Source, base_power, base_toughness);
        self.commit_life_gain(player, gain);
        if let Some(loss) = loss {
            self.apply_single_loss_plan(player, loss);
        }
    }

    pub(super) fn white_instant_or_sorcery(&self, item: &SpellView) -> bool {
        let Some(source) = item.source.filter(|_| item.kind == StackKind::Spell) else {
            return false;
        };
        let (kinds, colors) = if self.object_ref(source.id) == source.object
            && self.state.objects[source.id as usize].zone == Zone::Stack
        {
            (
                self.spell_face_kinds(source.object, source.card),
                characteristic_layers::stack_colors(self, source.id, source.card),
            )
        } else {
            (source.facts.kinds, source.facts.colors)
        };
        kinds & (4 | 8) != 0 && colors & (1 << ChoiceColor::White.index()) != 0
    }

    pub(super) fn resolving_white_spell_causes_life_gain(&self) -> bool {
        self.state.announcing.is_none()
            && self.state.activation_payment.is_none()
            && self
                .state
                .resolving
                .as_ref()
                .is_some_and(|resolution| self.white_instant_or_sorcery(&resolution.item))
    }

    pub(super) fn gain_life_from_mana_ability(&mut self, player: Player, base: i128) {
        let amount = self.plan_life_gain(player, base);
        self.commit_life_gain_caused_by(player, amount, false);
    }

    pub(super) fn gain_life(&mut self, player: Player, base: i128) {
        let amount = self.plan_life_gain(player, base);
        self.commit_life_gain(player, amount);
    }

    pub(super) fn gain_life_for_damage_event_players(&mut self, item: &SpellView) {
        let event = item
            .damage_event
            .or_rollback("life gain requires its damage event");
        let amount = i128::try_from(event.amount).capacity("damage life gain amount exhausted");
        if item.controller == event.player {
            self.gain_life(
                event.player,
                amount
                    .checked_mul(2)
                    .capacity("combined damage life gain exhausted"),
            );
            return;
        }
        let gains = [self.state.active, self.state.active.other()]
            .map(|player| (player, self.plan_life_gain(player, amount)));
        for (player, gain) in gains {
            self.commit_life_gain(player, gain);
        }
    }

    pub(super) fn plan_life_gain(&mut self, player: Player, base: i128) -> i128 {
        if base <= 0 {
            return 0;
        }
        // A retained mana event must use its settled amount without reopening
        // an ordered decision or querying providers from a different history.
        if let Some(amount) = self.take_frozen_mana_life_gain(player, base) {
            return amount;
        }
        let amount = self.choose_life_gain_amount(player, base);
        self.record_cast_mana_life_gain(player, base, amount);
        amount
    }
    pub(super) fn choose_life_gain_amount(&mut self, player: Player, base: i128) -> i128 {
        // A prohibition takes precedence and produces no life-gain event.
        let Some(mut effects) = replacements(self, player) else {
            return 0;
        };
        let mut amount = base;
        let mut doubles = effects
            .iter()
            .filter(|effect| effect.replacement == LifeGainReplacement::Double)
            .count();
        while doubles != 0 && doubles != effects.len() {
            let choice = self.select_life_gain_replacement(player, amount, &effects);
            let effect = effects.remove(choice);
            doubles -= usize::from(effect.replacement == LifeGainReplacement::Double);
            amount = effect.replacement.apply(amount);
        }
        // The remaining additions or doublings commute.
        for effect in effects {
            amount = effect.replacement.apply(amount);
        }
        amount
    }
}
