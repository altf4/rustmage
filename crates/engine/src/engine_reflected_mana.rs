//! Mana types the controller's lands could produce, irrespective of activation costs.
use super::ability_world::{CharacteristicWorld, ManaInWorld};
use super::*;
use crate::cards::ActivationOrigin;

pub(super) fn production<W: CharacteristicWorld + ?Sized>(
    world: &W,
    controller: Player,
    source: CardId,
    gates_only: bool,
    with_plus_one: Option<u16>,
) -> ManaProduction {
    production_with_amount(
        world,
        controller,
        gates_only,
        reflected_amount(world, source, with_plus_one),
    )
}

pub(super) fn production_with_amount<W: CharacteristicWorld + ?Sized>(
    world: &W,
    controller: Player,
    gates_only: bool,
    amount: u32,
) -> ManaProduction {
    let types = ability_evaluation::controlled_land_mana_types(world, controller, || {
        collect_types(world, controller)
    });
    let mask = types[usize::from(gates_only)];
    if mask == 0 || amount == 0 {
        ManaProduction::Fixed([0; 6])
    } else {
        ManaProduction::Choice { mask, amount }
    }
}

fn reflected_amount<W: CharacteristicWorld + ?Sized>(
    world: &W,
    source: CardId,
    with_plus_one: Option<u16>,
) -> u32 {
    u32::from(
        with_plus_one
            .filter(|_| world.counter_count(source, CounterKind::PlusOne) != 0)
            .unwrap_or(1),
    )
}

fn collect_types<W: CharacteristicWorld + ?Sized>(world: &W, controller: Player) -> [u8; 2] {
    let query = characteristic_query::CharacteristicQuery::in_world(world);
    let mut all_types = 0;
    let mut gate_types = 0;
    let mut gate_can_reflect_all_lands = false;
    let has_borrowing =
        borrowed_activations::has_shared_links(world) || inherited_activations::has_provider(world);
    let objects = world.game().state.objects.len();
    legality_work::charge(objects);
    for id in 0..objects {
        let id = id as CardId;
        let object = world.object(id);
        if object.zone != Zone::Battlefield
            || object.controller != controller
            || world.kinds(id) & 2 == 0
        {
            continue;
        }
        let card = world.definition(id);
        let gate = world.subtypes(id).has(card, "Gate");
        let mut land_types = query.intrinsic_mana(id).map_or(0, |color| 1 << color);
        let mut include = |recipe: ManaProduction| {
            let base = recipe.base();
            if let ManaProduction::ControlledLandManaTypes {
                gates_only,
                with_plus_one,
            } = base
            {
                // A Gate already belongs to both sets. Borrowing from Gates
                // never expands their types or the types among all lands.
                gate_can_reflect_all_lands |=
                    gate && !gates_only && reflected_amount(world, id, with_plus_one) > 0;
            } else {
                land_types |= mana_mask(base.nonreflecting_mana_in_world(world, id, controller));
            }
        };
        if query.printed_abilities_available(id) {
            for (index, ability) in legality_work::rows(card.activations()).iter().enumerate() {
                let index = index as u16;
                if ability.origin == ActivationOrigin::Battlefield
                    && !card.legacy_subtype_mana_activation(index)
                    && !card.self_granted_activation_template(index)
                    && (!card.grants_activation(index)
                        || world.source_activation_template_available(id, index))
                    && let Some(recipe) = ability.mana_production()
                {
                    include(recipe);
                }
            }
        }
        for grant in legality_work::rows(&query.mana_grants(id)) {
            include(grant.production);
        }
        for (grant, ability) in query.mana_templates(id) {
            legality_work::charge(1);
            if let Some(recipe) = grant.granting_card.activation(ability).mana_production() {
                include(recipe);
            }
        }
        if has_borrowing || card.borrows_activations() {
            for ability in legality_work::rows(&borrowed_activations::abilities(world, id)) {
                if let Some(recipe) = ability.mana_production() {
                    include(recipe);
                }
            }
        }
        all_types |= land_types;
        if gate {
            gate_types |= land_types;
        }
    }
    // A Gate which can echo all lands receives precisely the types of the
    // concrete land abilities. A closed cycle of reflected abilities adds no types.
    [
        all_types,
        if gate_can_reflect_all_lands {
            all_types
        } else {
            gate_types
        },
    ]
}

fn mana_mask(recipe: ManaProduction) -> u8 {
    let nonzero = |mask, (color, amount)| mask | (u8::from(amount != 0) << color);
    match recipe {
        ManaProduction::Fixed(mana) => mana.into_iter().enumerate().fold(0, nonzero),
        ManaProduction::ColorAmounts(amounts) => amounts.into_iter().enumerate().fold(0, nonzero),
        ManaProduction::Choice { mask, amount } | ManaProduction::Combination { mask, amount } => {
            if amount == 0 {
                0
            } else {
                mask
            }
        }
        ManaProduction::DistinctColorPair { amount }
        | ManaProduction::AnyColorChangingSource(amount) => {
            if amount == 0 {
                0
            } else {
                0b1_1111
            }
        }
        ManaProduction::Split(split) if split.total != 0 => {
            (1 << split.first.index()) | (1 << split.second.index())
        }
        _ => 0,
    }
}
