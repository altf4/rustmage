//! Amount replacements for life loss and prohibitions on paying life.
use super::ability_world::CharacteristicWorld;
use super::*;
use crate::cards::StaticAbilityFragment;

/// Read the static prohibition in the world at the point the cost is paid.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn cost_payment_allowed<W: CharacteristicWorld + ?Sized>(
    world: &W,
    restricted_purpose: bool,
    amount: i128,
) -> bool {
    if !restricted_purpose || amount == 0 {
        return true;
    }
    let is_prohibition = |fragment: &StaticAbilityFragment| {
        matches!(
            fragment,
            StaticAbilityFragment::CantPayLifeForSpellsOrNonmanaAbilities
        )
    };
    !world.static_sources().iter().any(|&source| {
        world.object(source).zone == Zone::Battlefield
            && world
                .definition(source)
                .static_ability_groups()
                .iter()
                .any(|group| group.fragments.iter().any(is_prohibition))
            && characteristic_query::CharacteristicQuery::in_world(world)
                .continuous_fragment_available(source, is_prohibition)
    })
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn item_cost_is_restricted(item: &SpellView) -> bool {
    match item.kind {
        StackKind::Spell => true,
        StackKind::ActivatedAbility { ability } => item
            .source
            .expect("activation source")
            .card
            .activation(ability)
            .mana_production()
            .is_none(),
        _ => false,
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn activation_payment_allowed<W: CharacteristicWorld + ?Sized>(
    world: &W,
    ability: &ActivatedAbility,
    route: ActivationCostRoute,
) -> bool {
    let amount = i128::from(ability.cost.life) + i128::from(route.extra_life());
    amount == 0 || cost_payment_allowed(world, ability.mana_production().is_none(), amount)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum LifeLossReplacement {
    Double,
    TransformToLife(u16),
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
    pub transforms: Vec<(ObjectRef, Option<Card>)>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn provides_transform(card: Card) -> bool {
    card.static_ability_groups()
        .iter()
        .flat_map(|g| g.fragments)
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
        for (ability, fragment) in card
            .static_ability_groups()
            .iter()
            .flat_map(|g| g.fragments)
            .enumerate()
        {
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
    pub(super) fn plan_life_loss(
        &mut self,
        player: Player,
        amount: i128,
        simultaneous_gain: i128,
    ) -> LossPlan {
        let mut plan = LossPlan {
            lost: amount.max(0),
            ..LossPlan::default()
        };
        if plan.lost == 0 || self.state.static_sources.is_empty() {
            return plan;
        }
        let mut remaining = effects(self, player);
        if remaining.is_empty() {
            return plan;
        }
        let prior = self.state.players[player.index()]
            .life
            .checked_add(simultaneous_gain)
            .capacity("simultaneous life total exhausted");
        while plan.lost > 0 {
            let applicable: Vec<_> = remaining
                .iter()
                .copied()
                .filter(|e| e.replacement == LifeLossReplacement::Double || plan.lost >= prior)
                .collect();
            let Some(first) = applicable.first() else {
                break;
            };
            let selected = if applicable.len() == 1
                || applicable
                    .iter()
                    .all(|e| e.replacement == LifeLossReplacement::Double)
            {
                *first
            } else {
                applicable[self.select_life_loss_replacement(player, plan.lost, &applicable)]
            };
            remaining.retain(|e| *e != selected);
            match selected.replacement {
                LifeLossReplacement::Double => {
                    plan.lost = plan
                        .lost
                        .checked_mul(2)
                        .capacity("life loss replacement exhausted");
                }
                LifeLossReplacement::TransformToLife(goal) => {
                    plan.transforms
                        .push((selected.source, self.life_replacement_face(selected.source)));
                    let offset = prior
                        .checked_sub(i128::from(goal))
                        .capacity("life loss replacement exhausted");
                    plan.lost = offset.max(0);
                    if offset < 0 {
                        plan.gained = self.choose_life_gain_amount(
                            player,
                            offset
                                .checked_neg()
                                .capacity("life gain replacement exhausted"),
                        );
                    }
                }
            }
        }
        plan
    }

    fn life_replacement_face(&self, source: ObjectRef) -> Option<Card> {
        self.can_transform_permanent(source)
            .then(|| self.permanent_transform_face(source))
            .flatten()
    }
    pub(super) fn retained_loss_possible(&self, plan: &LossPlan) -> bool {
        plan.transforms.iter().all(|&(source, face)| {
            self.on_battlefield(source.card)
                && self.object_ref(source.card) == source
                && self.life_replacement_face(source) == face
        })
    }

    pub(super) fn commit_loss_plan(&mut self, player: Player, plan: &LossPlan) {
        self.lose_life_unobserved(player, plan.lost);
        for &(source, transformed) in &plan.transforms {
            if transformed.is_some() {
                self.transform_permanent(source);
            }
        }
        if plan.gained > 0 {
            self.commit_life_gain(player, plan.gained);
        }
    }

    pub(super) fn observe_loss_plans(&mut self, plans: &[LossPlan; 2]) {
        let mut failed = [false; 2];
        for player in [self.state.active, self.state.active.other()] {
            let plan = &plans[player.index()];
            self.life_lost_event(player, plan.lost);
            failed[player.index()] = plan.transforms.iter().any(|(_, face)| face.is_none());
        }
        if failed != [false; 2] {
            let lost = self.allowed_game_losses(failed);
            self.chosen_player_loss_triggers(lost);
            self.commit_game_losses(lost);
        }
    }

    pub(super) fn apply_single_loss_plan(&mut self, player: Player, plan: LossPlan) {
        self.commit_loss_plan(player, &plan);
        let mut plans = [LossPlan::default(), LossPlan::default()];
        plans[player.index()] = plan;
        self.observe_loss_plans(&plans);
    }
}
