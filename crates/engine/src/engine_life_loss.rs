//! Amount replacements for life loss and prohibitions on paying life.
use super::ability_world::CharacteristicWorld;
use super::*;
use crate::cards::StaticAbilityFragment;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy)]
pub(super) enum CostKind {
    Other,
    SpellOrNonmanaActivation,
    ManaActivation,
}

impl CostKind {
    pub(super) fn activation(ability: &ActivatedAbility) -> Self {
        if ability.mana_production().is_some() {
            Self::ManaActivation
        } else {
            Self::SpellOrNonmanaActivation
        }
    }

    pub(super) fn item(item: &SpellView) -> Self {
        match item.kind {
            StackKind::Spell => Self::SpellOrNonmanaActivation,
            StackKind::ActivatedAbility { ability } => Self::activation(
                item.source
                    .or_rollback("activation source")
                    .card
                    .activation(ability),
            ),
            _ => Self::Other,
        }
    }
}

pub(super) fn nonland_sacrifice_cost_prohibited<W: CharacteristicWorld + ?Sized>(
    world: &W,
) -> bool {
    cost_prohibition_active(world, |fragment| {
        matches!(
            fragment,
            StaticAbilityFragment::CantPayLifeOrSacrificeNonlandsForSpellsOrAbilities
        )
    })
}

/// Read the static prohibition in the world at the point the cost is paid.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn cost_payment_allowed<W: CharacteristicWorld + ?Sized>(
    world: &W,
    kind: CostKind,
    amount: i128,
) -> bool {
    if amount == 0 || matches!(kind, CostKind::Other) {
        return true;
    }
    !cost_prohibition_active(world, |fragment| match fragment {
        StaticAbilityFragment::CantPayLifeOrSacrificeNonlandsForSpellsOrAbilities => true,
        StaticAbilityFragment::CantPayLifeForSpellsOrNonmanaAbilities => {
            matches!(kind, CostKind::SpellOrNonmanaActivation)
        }
        _ => false,
    })
}

fn cost_prohibition_active<W: CharacteristicWorld + ?Sized>(
    world: &W,
    is_prohibition: impl Fn(&StaticAbilityFragment) -> bool + Copy,
) -> bool {
    world.static_sources().iter().any(|&source| {
        world.object(source).zone == Zone::Battlefield
            && world
                .definition(source)
                .static_fragments()
                .any(is_prohibition)
            && characteristic_query::CharacteristicQuery::in_world(world)
                .continuous_fragment_available(source, is_prohibition)
    })
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn activation_payment_allowed<W: CharacteristicWorld + ?Sized>(
    world: &W,
    ability: &ActivatedAbility,
    route: ActivationCostRoute,
    mana_activation_life_increase: u64,
) -> bool {
    let kind = CostKind::activation(ability);
    let amount = i128::from(ability.cost.life)
        + i128::from(route.extra_life())
        + if matches!(kind, CostKind::ManaActivation) {
            i128::from(mana_activation_life_increase)
        } else {
            0
        };
    cost_payment_allowed(world, kind, amount)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum LifeLossReplacement {
    Double,
    TransformToLife(u16),
    DamageLifeFloor,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct DamageLifeFloorView {
    pub player: Player,
    pub source: ObjectRef,
    pub source_card: Card,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct LifeLossEffect {
    pub source: ObjectRef,
    pub source_card: Card,
    pub ability: u16,
    pub replacement: LifeLossReplacement,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LifeLossChoice {
    pub player: Player,
    pub amount: i128,
    pub effects: Vec<LifeLossEffect>,
}

/// The exact resolved changes are retained for completed mana abilities.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct LossPlan {
    pub lost: i128,
    pub gained: i128,
    pub transforms: legality_work::Rows<(ObjectRef, Option<Card>)>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn provides_transform(card: Card) -> bool {
    card.static_fragments()
        .any(|f| matches!(f, StaticAbilityFragment::TransformOnLethalLifeLoss { .. }))
}

fn effects<W: CharacteristicWorld + ?Sized>(world: &W, player: Player) -> Vec<LifeLossEffect> {
    let query = characteristic_query::CharacteristicQuery::in_world(world);
    let mut effects = Vec::new();
    for &id in world.static_sources() {
        let source = world.object(id);
        if source.zone != Zone::Battlefield {
            continue;
        }
        let card = world.definition(id);
        for (ability, fragment) in card.static_fragments().enumerate() {
            let replacement = match *fragment {
                StaticAbilityFragment::OpponentLifeLossDoubleOnOwnTurn
                    if source.controller != player
                        && source.controller == world.game().state.active =>
                {
                    LifeLossReplacement::Double
                }
                StaticAbilityFragment::TransformOnLethalLifeLoss { life }
                    if source.controller == player =>
                {
                    LifeLossReplacement::TransformToLife(life)
                }
                _ => continue,
            };
            if query.continuous_fragment_available(id, |f| std::ptr::eq(f, fragment)) {
                effects.push(LifeLossEffect {
                    source: world.reference(id),
                    source_card: card,
                    ability: u16::try_from(ability).capacity("life loss ability index"),
                    replacement,
                });
            }
        }
    }
    effects
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn replacement_amount<W: CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
    base: i128,
) -> i128 {
    if base <= 0 {
        return 0;
    }
    effects(world, player)
        .into_iter()
        .filter(|e| e.replacement == LifeLossReplacement::Double)
        .fold(base, |n, _| {
            n.checked_mul(2).capacity("life loss replacement exhausted")
        })
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn damage_life_floor_this_turn(&mut self, item: &SpellView) {
        let source = item.source.or_rollback("damage life floor source");
        self.state
            .roles
            .get_or_insert_default()
            .damage_life_floors
            .push(DamageLifeFloorView {
                player: item.controller,
                source: source.object,
                source_card: source.card,
            });
    }

    pub(super) fn plan_life_loss(
        &mut self,
        player: Player,
        amount: i128,
        simultaneous_gain: i128,
    ) -> LossPlan {
        self.plan_life_loss_results(
            player,
            amount,
            simultaneous_gain,
            false,
            &mut [],
            &mut Vec::new(),
        )
    }

    pub(super) fn plan_damage_life_loss(
        &mut self,
        player: Player,
        amount: i128,
        simultaneous_gain: i128,
        converted_lifelink: &mut [&mut i128],
        applied_life_gains: &mut Vec<life_gain::LifeGainReplacementEffect>,
    ) -> LossPlan {
        self.plan_life_loss_results(
            player,
            amount,
            simultaneous_gain,
            true,
            converted_lifelink,
            applied_life_gains,
        )
    }

    pub(super) fn plan_converted_life_gain(
        &mut self,
        player: Player,
        amount: i128,
        applied: &mut Vec<life_gain::LifeGainReplacementEffect>,
    ) -> LossPlan {
        self.plan_life_loss_results(player, amount, 0, false, &mut [], applied)
    }

    fn plan_life_loss_results(
        &mut self,
        player: Player,
        amount: i128,
        simultaneous_gain: i128,
        damage_result: bool,
        converted_lifelink: &mut [&mut i128],
        applied_life_gains: &mut Vec<life_gain::LifeGainReplacementEffect>,
    ) -> LossPlan {
        let mut plan = LossPlan {
            lost: amount.max(0),
            ..LossPlan::default()
        };
        let mut converted_total = converted_lifelink
            .iter()
            .try_fold(0i128, |total, loss| total.checked_add(**loss))
            .capacity("simultaneous converted lifelink exhausted");
        if plan.lost == 0 && converted_total == 0 {
            return plan;
        }
        let current_life = self.state.players[player.index()].life;
        let damage_floors = self.state.roles.as_ref().filter(|roles| {
            damage_result
                && plan.lost > 0
                && current_life > 0
                && !roles.damage_life_floors.is_empty()
        });
        if self.state.static_sources.is_empty() && damage_floors.is_none() {
            return plan;
        }
        let mut remaining = effects(self, player);
        if let Some(roles) = damage_floors {
            remaining.extend(
                roles
                    .damage_life_floors
                    .iter()
                    .enumerate()
                    .filter(|(_, floor)| floor.player == player)
                    .map(|(index, floor)| LifeLossEffect {
                        source: floor.source,
                        source_card: floor.source_card,
                        // Each resolved instance has an independent replacement key.
                        ability: u16::MAX - u16::try_from(index).capacity("life floor index"),
                        replacement: LifeLossReplacement::DamageLifeFloor,
                    }),
            );
        }
        if remaining.is_empty() {
            return plan;
        }
        let prior = current_life
            .checked_add(simultaneous_gain)
            .capacity("simultaneous life total exhausted");
        while plan.lost > 0 || converted_total > 0 {
            let total_loss = plan
                .lost
                .checked_add(converted_total)
                .capacity("simultaneous life loss exhausted");
            let applicable: Vec<_> = remaining
                .iter()
                .copied()
                .filter(|effect| match effect.replacement {
                    LifeLossReplacement::Double => true,
                    LifeLossReplacement::DamageLifeFloor => plan.lost > 0 && total_loss >= prior,
                    LifeLossReplacement::TransformToLife(_) => total_loss >= prior,
                })
                .collect();
            let Some(first) = applicable.first() else {
                break;
            };
            let selected = if applicable.len() == 1
                || applicable.iter().all(|e| {
                    e.replacement == first.replacement
                        && matches!(
                            e.replacement,
                            LifeLossReplacement::Double | LifeLossReplacement::DamageLifeFloor
                        )
                }) {
                *first
            } else {
                applicable[self.select_life_loss_replacement(player, total_loss, &applicable)]
            };
            remaining.retain(|e| *e != selected);
            match selected.replacement {
                LifeLossReplacement::Double => {
                    plan.lost = plan
                        .lost
                        .checked_mul(2)
                        .capacity("life loss replacement exhausted");
                    for loss in &mut *converted_lifelink {
                        **loss = loss
                            .checked_mul(2)
                            .capacity("life loss replacement exhausted");
                    }
                    converted_total = converted_total
                        .checked_mul(2)
                        .capacity("simultaneous converted lifelink exhausted");
                }
                LifeLossReplacement::DamageLifeFloor => {
                    // This replacement changes damage's own life loss. It
                    // cannot prevent the separate losses from converted gains.
                    plan.lost = prior
                        .saturating_sub(converted_total)
                        .saturating_sub(1)
                        .max(0);
                }
                LifeLossReplacement::TransformToLife(goal) => {
                    // A replacement of the combined resulting life total
                    // supersedes the losses that would have produced it.
                    for loss in &mut *converted_lifelink {
                        **loss = 0;
                    }
                    converted_total = 0;
                    plan.transforms.push((
                        selected.source,
                        self.unbound_transform_face(selected.source),
                    ));
                    let offset = prior
                        .checked_sub(i128::from(goal))
                        .capacity("life loss replacement exhausted");
                    plan.lost = offset.max(0);
                    if offset < 0 {
                        let gain = offset
                            .checked_neg()
                            .capacity("life gain replacement exhausted");
                        match self.choose_life_gain_amount(player, gain, applied_life_gains) {
                            life_gain::LifeGainAmount::Gain(amount) => plan.gained = amount,
                            life_gain::LifeGainAmount::Lose(amount) => plan.lost = amount,
                        }
                    }
                }
            }
        }
        plan
    }

    pub(super) fn retained_loss_possible(&self, plan: &LossPlan) -> bool {
        plan.transforms.iter().all(|&(source, face)| {
            self.on_battlefield(source.card)
                && self.object_ref(source.card) == source
                && self.unbound_transform_face(source) == face
        })
    }

    pub(super) fn commit_loss_plan(&mut self, player: Player, plan: &LossPlan) -> bool {
        self.commit_loss_plan_caused_by(player, plan, self.resolving_white_spell_causes_life_gain())
    }

    fn commit_loss_plan_caused_by(
        &mut self,
        player: Player,
        plan: &LossPlan,
        from_white_spell: bool,
    ) -> bool {
        let first = self.state.players[player.index()].life_lost_this_turn == 0;
        self.lose_life_unobserved(player, plan.lost);
        for &(source, transformed) in &plan.transforms {
            if transformed.is_some() {
                self.transform_permanent(source);
            }
        }
        if plan.gained > 0 {
            self.commit_life_gain_caused_by(player, plan.gained, from_white_spell);
        }
        first
    }

    pub(super) fn commit_and_observe_loss_plans(
        &mut self,
        plans: &[LossPlan; 2],
        order: [Player; 2],
    ) {
        self.commit_and_observe_loss_plans_caused_by(
            plans,
            order,
            self.resolving_white_spell_causes_life_gain(),
        );
    }

    pub(super) fn commit_and_observe_loss_plans_caused_by(
        &mut self,
        plans: &[LossPlan; 2],
        order: [Player; 2],
        from_white_spell: bool,
    ) {
        let mut first = [false; 2];
        for player in order {
            first[player.index()] =
                self.commit_loss_plan_caused_by(player, &plans[player.index()], from_white_spell);
        }
        self.observe_loss_plans(plans, first);
    }

    pub(super) fn observe_loss_plans(&mut self, plans: &[LossPlan; 2], first: [bool; 2]) {
        let mut failed = [false; 2];
        for player in [self.state.active, self.state.active.other()] {
            let plan = &plans[player.index()];
            self.life_lost_event(player, plan.lost, first[player.index()]);
            failed[player.index()] = plan.transforms.iter().any(|(_, face)| face.is_none());
        }
        if failed != [false; 2] {
            self.resolve_explicit_game_losses(failed);
        }
    }

    pub(super) fn apply_single_loss_plan(&mut self, player: Player, plan: LossPlan) {
        self.apply_single_loss_plan_caused_by(
            player,
            plan,
            self.resolving_white_spell_causes_life_gain(),
        );
    }

    pub(super) fn apply_single_loss_plan_caused_by(
        &mut self,
        player: Player,
        plan: LossPlan,
        from_white_spell: bool,
    ) {
        let mut plans = [LossPlan::default(), LossPlan::default()];
        plans[player.index()] = plan;
        self.commit_and_observe_loss_plans_caused_by(
            &plans,
            [player, player.other()],
            from_white_spell,
        );
    }
}
