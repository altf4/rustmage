//! Mana types the controller's lands could produce, irrespective of activation costs.
use super::ability_world::{CharacteristicWorld, ManaInWorld};
use super::*;
use crate::cards::{ActivationOrigin, CREATURE_TYPES};
use std::cell::OnceCell;
use std::collections::BTreeMap;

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
    let mask = types(world, controller)[usize::from(gates_only)];
    if mask == 0 || amount == 0 {
        ManaProduction::Fixed([0; 6])
    } else {
        ManaProduction::Choice { mask, amount }
    }
}

pub(super) fn land_color<W: CharacteristicWorld + ?Sized>(
    world: &W,
    controller: Player,
    basic_only: bool,
) -> ManaProduction {
    let mask = types(world, controller)[if basic_only { 2 } else { 0 }] & 31;
    if mask == 0 {
        ManaProduction::Fixed([0; 6])
    } else {
        ManaProduction::Choice { mask, amount: 1 }
    }
}

fn types<W: CharacteristicWorld + ?Sized>(world: &W, controller: Player) -> [u8; 3] {
    ability_evaluation::during_visit(world, || {
        ability_evaluation::controlled_land_mana_types(world, controller, || {
            let mut own = collect_types(world, controller);
            // A land may itself gain an ability reflecting opposing lands. One
            // pass over both sides closes the two-player cycle, since reflecting
            // colors cannot introduce a type without a concrete source.
            if own.reflects_opponent {
                let other = collect_types(world, controller.other());
                let mut colors = other.all & 31;
                if other.reflects_opponent {
                    colors |= own.all & 31;
                }
                own.all |= colors;
                if own.gates_reflect_opponent {
                    own.gates |= colors;
                }
                if own.basics_reflect_opponent {
                    own.basics |= colors;
                }
            }
            own.gates |= own.all & own.gates_from_all;
            own.basics |= own.all & own.basics_from_all;
            // A basic can reflect a Gate, or vice versa. A cycle between
            // the subsets only propagates existing types, never creates one.
            if own.gates_from_basics {
                own.gates |= own.basics & 31;
            }
            if own.basics_from_gates {
                own.basics |= own.gates;
            }
            [own.all, own.gates, own.basics]
        })
    })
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

/// Discard activation costs and riders while sampling production effects from
/// the same borrowed world. Share board-wide facts between copies of an ability.
#[derive(Default)]
struct TypeFacts {
    legendary_colors: OnceCell<u8>,
    legendary_creature_or_planeswalker_colors: OnceCell<u8>,
    controlled_colors: OnceCell<u8>,
    monocolored: OnceCell<u8>,
    devotion: OnceCell<u8>,
    greatest_power: OnceCell<Option<i128>>,
    creature_types: OnceCell<[bool; CREATURE_TYPES.len()]>,
    subtype_presence: BTreeMap<&'static str, bool>,
    controller_statistics: BTreeMap<usize, bool>,
    valuable_artifact: OnceCell<bool>,
    linked_colors: OnceCell<linear::IdMap<linear::IdMap<u8>>>,
    craft_colors: OnceCell<linear::IdMap<u8>>,
}

fn controlled_permanents<W: CharacteristicWorld + ?Sized>(
    world: &W,
    controller: Player,
) -> impl Iterator<Item = CardId> + '_ {
    legality_work::charge(world.game().state.objects.len());
    (0..world.game().state.objects.len() as CardId).filter(move |&id| {
        let object = world.object(id);
        object.zone == Zone::Battlefield && object.controller == controller
    })
}

fn exiled_card_colors<W: CharacteristicWorld + ?Sized>(world: &W, object: ObjectRef) -> u8 {
    let card = world.object(object.card);
    if card.zone == Zone::Exile && card.is_card() && world.reference(object.card) == object {
        world.colors(object.card) & 31
    } else {
        0
    }
}

fn origin_key(origin: Option<u64>) -> u128 {
    origin.map_or(0, |origin| u128::from(origin) + 1)
}

fn resolved_mana_grants<W: CharacteristicWorld + ?Sized>(
    world: &W,
) -> linear::IdMap<Vec<(u64, ManaProduction)>> {
    let mut indexed = linear::IdMap::<Vec<_>>::default();
    if let Some(rows) = &world.game().state.self_granted_abilities {
        for row in rows.iter() {
            legality_work::charge(1);
            if row
                .expires_turn
                .is_some_and(|turn| turn != world.game().state.turn)
            {
                continue;
            }
            if let Some(ability) = row.kind.activation()
                && let Some(recipe) = row.granting_card.activation(ability).mana_production()
            {
                indexed
                    .entry(linear::identity(Some(row.recipient)))
                    .push((row.timestamp, recipe));
            }
        }
    }
    indexed
}

fn controller_statistic(root: StatValue) -> bool {
    let independent = std::cell::Cell::new(true);
    linear::stat(root, |value| {
        let available = match value {
            StatValue::Fixed(_)
            | StatValue::LargestControlledCreatureTypeGroup
            | StatValue::LifeGainedThisTurn => true,
            StatValue::Count(filter)
            | StatValue::CountAllKinds(filter)
            | StatValue::OwnTurnCountAtLeast { filter, .. } => !filter.other,
            StatValue::ControlledCreaturePowerAtLeast { other, .. } => !other,
            _ => false,
        };
        independent.set(independent.get() && available);
        0
    });
    independent.into_inner()
}

impl TypeFacts {
    fn controller_highest_power<W: CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        controller: Player,
    ) -> Option<i128> {
        *self.greatest_power.get_or_init(|| {
            controlled_permanents(world, controller)
                .filter(|&id| world.kinds(id) & 1 != 0)
                .map(|id| world.power(id))
                .max()
        })
    }

    fn positive_stat<W: CharacteristicWorld + ?Sized>(
        &mut self,
        world: &W,
        controller: Player,
        source: CardId,
        statistic: &'static StatValue,
        words: TextChanges,
    ) -> bool {
        if matches!(statistic, StatValue::CreaturesOfChosenType) {
            let Some(EntryChoiceValue::CreatureType(kind)) =
                world.entry_value(world.reference(source))
            else {
                return false;
            };
            let present = self.creature_types.get_or_init(|| {
                let mut present = [false; CREATURE_TYPES.len()];
                for id in
                    controlled_permanents(world, controller).filter(|&id| world.kinds(id) & 1 != 0)
                {
                    for index in world
                        .subtypes(id)
                        .creature_type_set(world.definition(id))
                        .indices()
                    {
                        present[index] = true;
                    }
                }
                present
            });
            return present[kind.index()];
        }
        let evaluate = || {
            world.game().stat_with_words(
                world,
                *statistic,
                world.reference(source),
                controller,
                &|| {
                    world
                        .game()
                        .craft_material_power(world, world.reference(source))
                },
                words,
            ) > 0
        };
        // The address alone identifies the unmodified printed expression.
        if words.is_empty() && controller_statistic(*statistic) {
            *self
                .controller_statistics
                .entry(std::ptr::from_ref(statistic).addr())
                .or_insert_with(evaluate)
        } else {
            evaluate()
        }
    }

    fn linked_mana_colors<W: CharacteristicWorld + ?Sized>(&self, world: &W, id: CardId) -> u8 {
        let sources = self.linked_colors.get_or_init(|| {
            let mut sources = linear::IdMap::<linear::IdMap<u8>>::default();
            if let Some(choices) = &world.game().state.linked_choices {
                let hidden = world.game().face_down_exile_identities();
                for link in choices.links.iter() {
                    legality_work::charge(1);
                    if link.acquired_link_cohort.is_none()
                        && !hidden.contains(linear::identity(Some(link.exiled)))
                    {
                        *sources
                            .entry(linear::identity(Some(link.source)))
                            .entry(origin_key(link.ability_origin)) |=
                            exiled_card_colors(world, link.exiled);
                    }
                }
            }
            sources
        });
        sources
            .get(linear::identity(Some(world.reference(id))))
            .and_then(|origins| origins.get(origin_key(world.ability_origin(id))))
            .copied()
            .unwrap_or(0)
    }

    fn crafted_mana_colors<W: CharacteristicWorld + ?Sized>(&self, world: &W, id: CardId) -> u8 {
        let sources = self.craft_colors.get_or_init(|| {
            let mut sources = linear::IdMap::<u8>::default();
            if let Some(choices) = &world.game().state.linked_choices {
                for link in choices.craft_links.iter() {
                    legality_work::charge(1);
                    *sources.entry(linear::identity(Some(link.source))) |=
                        exiled_card_colors(world, link.exiled);
                }
            }
            sources
        });
        let source = world.reference(id);
        let mut result = sources
            .get(linear::identity(Some(source)))
            .copied()
            .unwrap_or(0);
        for &material in world.projected_craft_materials(source) {
            legality_work::charge(1);
            result |= exiled_card_colors(world, material);
        }
        result
    }

    fn production_mask<W: CharacteristicWorld + ?Sized>(
        &mut self,
        world: &W,
        controller: Player,
        source: CardId,
        recipe: ManaProduction,
        words: TextChanges,
    ) -> u8 {
        let when = |active: bool, mask| if active { mask } else { 0 };
        match recipe {
            ManaProduction::TapLegendaryPermanentColor => {
                *self.legendary_colors.get_or_init(|| {
                    controlled_permanents(world, controller)
                        .filter(|&id| world.legendary(id))
                        .fold(0, |mask, id| mask | world.colors(id))
                })
            }
            ManaProduction::TapLegendaryCreatureOrPlaneswalkerColor => *self
                .legendary_creature_or_planeswalker_colors
                .get_or_init(|| {
                    controlled_permanents(world, controller)
                        .filter(|&id| {
                            world.legendary(id)
                                && world.kinds(id) & (1 | crate::cards::PLANESWALKER_KIND) != 0
                        })
                        .fold(0, |mask, id| mask | world.colors(id))
                }),
            ManaProduction::ColorsAmongControlledPermanents => {
                *self.controlled_colors.get_or_init(|| {
                    controlled_permanents(world, controller)
                        .fold(0, |mask, id| mask | world.colors(id))
                })
            }
            ManaProduction::MonocoloredPermanentColors => *self.monocolored.get_or_init(|| {
                controlled_permanents(world, controller)
                    .map(|id| world.colors(id))
                    .filter(|colors| colors.count_ones() == 1)
                    .fold(0, |mask, colors| mask | colors)
            }),
            ManaProduction::Devotion => *self.devotion.get_or_init(|| {
                mana_mask(recipe.nonreflecting_mana_in_world(world, source, controller, words))
            }),
            ManaProduction::TapSourcePowerChoice { mask } => when(world.power(source) > 0, mask),
            ManaProduction::TapGreatestControlledCreaturePower { colors } => when(
                self.controller_highest_power(world, controller)
                    .is_some_and(|power| power > 0),
                colors,
            ),
            ManaProduction::TapChoiceAtCreaturePowerThreshold {
                colors,
                power,
                below,
                at_least,
            } => {
                let meets = self
                    .controller_highest_power(world, controller)
                    .is_some_and(|greatest| greatest >= i128::from(power));
                when(if meets { at_least } else { below } > 0, colors)
            }
            ManaProduction::TapManaAtCreaturePowerThreshold {
                color,
                power,
                below,
                at_least,
            } => {
                let meets = self
                    .controller_highest_power(world, controller)
                    .is_some_and(|greatest| greatest >= i128::from(power));
                when(if meets { at_least } else { below } > 0, 1 << color)
            }
            ManaProduction::DistinctCreaturePowers => when(
                self.controller_highest_power(world, controller).is_some(),
                31,
            ),
            ManaProduction::LinkedExileCardColor => self.linked_mana_colors(world, source),
            ManaProduction::CraftMaterialColors => self.crafted_mana_colors(world, source),
            ManaProduction::ChoiceStat { colors, amount } => when(
                self.positive_stat(world, controller, source, amount, words),
                colors,
            ),
            ManaProduction::CountSubtype { color, subtype } => {
                let subtype = words.subtype(subtype);
                let present = *self.subtype_presence.entry(subtype).or_insert_with(|| {
                    controlled_permanents(world, controller)
                        .any(|id| world.subtypes(id).has(world.definition(id), subtype))
                });
                when(present, 1 << color)
            }
            // The existing variable-sacrifice recipe uses the mana value of
            // the sacrifice selected by the effect's printed artifact cost.
            ManaProduction::SacrificeManaValue(color) => {
                let produces_mana = *self.valuable_artifact.get_or_init(|| {
                    controlled_permanents(world, controller)
                        .any(|id| world.kinds(id) & 16 != 0 && world.mana_value(id) > 0)
                });
                when(produces_mana, 1 << color.index())
            }
            _ => mana_mask(recipe.nonreflecting_mana_in_world(world, source, controller, words)),
        }
    }
}

#[derive(Default)]
struct LandTypes {
    all: u8,
    gates: u8,
    gates_from_all: u8,
    basics: u8,
    basics_from_all: u8,
    basics_from_gates: bool,
    gates_from_basics: bool,
    basics_reflect_opponent: bool,
    reflects_opponent: bool,
    gates_reflect_opponent: bool,
}

fn collect_types<W: CharacteristicWorld + ?Sized>(world: &W, controller: Player) -> LandTypes {
    let query = characteristic_query::CharacteristicQuery::in_world(world);
    let mut types = LandTypes::default();
    let mut facts = TypeFacts::default();
    let active_mana = resolved_mana_grants(world);
    let layers = if inherited_activations::has_provider(world) {
        ability_evaluation::evaluate_inherited(world)
    } else {
        ability_evaluation::evaluate_abilities(world)
    };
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
        let basic = card.is_basic_land();
        let mut land_types = query.intrinsic_mana(id).map_or(0, |color| 1 << color);
        let mut include = |recipe: ManaProduction, words: TextChanges| {
            let base = recipe.base();
            match base {
                ManaProduction::ControlledLandManaTypes {
                    gates_only,
                    with_plus_one,
                } => {
                    if reflected_amount(world, id, with_plus_one) > 0 {
                        if gate && !gates_only {
                            types.gates_from_all = 0b11_1111;
                        }
                        if basic && !gates_only {
                            types.basics_from_all = 0b11_1111;
                        }
                        types.basics_from_gates |= basic && gates_only;
                    }
                }
                ManaProduction::BasicLandManaColors => {
                    types.gates_from_basics |= gate;
                }
                ManaProduction::LandManaColors { opponent: false } => {
                    if gate {
                        types.gates_from_all |= 31;
                    }
                    if basic {
                        types.basics_from_all |= 31;
                    }
                }
                ManaProduction::LandManaColors { opponent: true } => {
                    types.reflects_opponent = true;
                    types.gates_reflect_opponent |= gate;
                    types.basics_reflect_opponent |= basic;
                }
                _ => land_types |= facts.production_mask(world, controller, id, base, words),
            }
        };
        if query.printed_mana_abilities_available(id) {
            for (index, ability) in legality_work::rows(card.activations()).iter().enumerate() {
                let index = index as u16;
                if ability.origin == ActivationOrigin::Battlefield
                    && !card.self_granted_activation_template(index)
                    && (!card.grants_activation(index)
                        || world.source_activation_template_available(id, index))
                    && let Some(recipe) = ability.mana_production()
                {
                    // CR 106.7 ignores whether the activation costs can
                    // currently be paid, including removing counters.
                    if let Some((_, mask)) = ability.variable_counter_mana() {
                        include(
                            ManaProduction::Combination { mask, amount: 1 },
                            object.text_changes,
                        );
                    } else {
                        include(recipe, object.text_changes);
                    }
                }
            }
        }
        let recipient = world.reference(id);
        if let Some(grants) = active_mana.get(linear::identity(Some(recipient))) {
            for &(timestamp, recipe) in grants {
                legality_work::charge(1);
                if query.self_grant_available(recipient, timestamp) {
                    include(recipe, TextChanges::default());
                }
            }
        }
        for grant in legality_work::rows(&layers.result.objects[id as usize].mana) {
            let words = if matches!(
                grant.origin,
                Some(ability_order::ManaGrantOrigin::Static { .. })
            ) {
                world.object(grant.source.card).text_changes
            } else {
                TextChanges::default()
            };
            include(grant.production, words);
        }
        for (grant, ability) in query.mana_templates(id) {
            legality_work::charge(1);
            if let Some(recipe) = grant.granting_card.activation(ability).mana_production() {
                include(recipe, world.object(grant.source.card).text_changes);
            }
        }
        query.visit_shared_mana_recipes(id, |recipe| include(recipe, TextChanges::default()));
        if card.borrows_activations() {
            for ability in legality_work::rows(&borrowed_activations::local_abilities(world, id)) {
                if let Some(recipe) = ability.mana_production() {
                    include(recipe, ability.words);
                }
            }
        }
        for ability in legality_work::rows(&layers.result.objects[id as usize].inherited) {
            if let Some(recipe) = ability.mana_production() {
                include(recipe, ability.words);
            }
        }
        types.all |= land_types;
        if gate {
            types.gates |= land_types;
        }
        if basic {
            types.basics |= land_types;
        }
    }
    types
}

fn mana_mask(recipe: ManaProduction) -> u8 {
    let nonzero = |mask, (color, amount)| mask | (u8::from(amount != 0) << color);
    match recipe {
        ManaProduction::Fixed(mana) => mana.into_iter().enumerate().fold(0, nonzero),
        ManaProduction::ColorAmounts(amounts) => amounts.into_iter().enumerate().fold(0, nonzero),
        ManaProduction::Choice { mask, amount: 1.. }
        | ManaProduction::Combination { mask, amount: 1.. } => mask,
        ManaProduction::Choice { amount: 0, .. }
        | ManaProduction::Combination { amount: 0, .. } => 0,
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
