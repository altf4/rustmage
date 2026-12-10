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

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn replacement_amount<W: CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
    base: i128,
) -> i128 {
    if base <= 0 {
        return 0;
    }
    let query = characteristic_query::CharacteristicQuery::in_world(world);
    let active = world.game().state.active;
    let mut amount = base;
    for &id in world.static_sources() {
        let source = world.object(id);
        if source.zone != Zone::Battlefield
            || source.controller != active
            || source.controller == player
        {
            continue;
        }
        for fragment in world
            .definition(id)
            .static_ability_groups()
            .iter()
            .flat_map(|group| group.fragments)
        {
            if matches!(
                fragment,
                StaticAbilityFragment::OpponentLifeLossDoubleOnOwnTurn
            ) && query
                .continuous_fragment_available(id, |candidate| std::ptr::eq(candidate, fragment))
            {
                amount = amount
                    .checked_mul(2)
                    .capacity("life loss replacement exhausted");
            }
        }
    }
    amount
}
