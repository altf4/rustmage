//! Earlier-layer count expressions; deliberately no derived-stat recursion.
use super::*;
use crate::cards::{ARTIFACT_KIND, CREATURE_KIND, PLANESWALKER_KIND};
use ability_world::CharacteristicWorld;

#[cfg(feature = "test-support")]
thread_local! {
    static DEVOTION_ROWS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static TOTAL_MANA_VALUE_ROWS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static BASIC_LAND_COUNT_ROWS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static CONTROLLED_ARTIFACT_COUNT_ROWS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static CONTROLLED_PIRATE_COUNT_ROWS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static CONTROLLED_RAT_COUNT_ROWS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static GRAVEYARD_COUNT_ROWS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static GRAVEYARD_CARD_TYPE_ROWS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(feature = "test-support")]
impl Game {
    pub fn take_devotion_rows() -> usize {
        DEVOTION_ROWS.replace(0)
    }

    pub fn take_total_mana_value_rows() -> usize {
        TOTAL_MANA_VALUE_ROWS.replace(0)
    }

    pub fn take_basic_land_count_rows() -> usize {
        BASIC_LAND_COUNT_ROWS.replace(0)
    }

    pub fn take_controlled_artifact_count_rows() -> usize {
        CONTROLLED_ARTIFACT_COUNT_ROWS.replace(0)
    }

    pub fn take_controlled_pirate_count_rows() -> usize {
        CONTROLLED_PIRATE_COUNT_ROWS.replace(0)
    }

    pub fn take_controlled_rat_count_rows() -> usize {
        CONTROLLED_RAT_COUNT_ROWS.replace(0)
    }

    pub fn take_graveyard_count_rows() -> usize {
        GRAVEYARD_COUNT_ROWS.replace(0)
    }

    pub fn take_graveyard_card_type_rows() -> usize {
        GRAVEYARD_CARD_TYPE_ROWS.replace(0)
    }
}

fn record_graveyard_card_type_walk(rows: usize) {
    legality_work::charge(rows);
    #[cfg(feature = "test-support")]
    GRAVEYARD_CARD_TYPE_ROWS.set(GRAVEYARD_CARD_TYPE_ROWS.get().saturating_add(rows));
}

/// Effective types of physical graveyard cards, including which types can
/// survive the removal of one exact card in a cast proposal.
#[derive(Clone, Copy, Default)]
pub(super) struct GraveyardCardTypes {
    pub(super) present: [u16; 2],
    duplicate: [u16; 2],
}

impl GraveyardCardTypes {
    pub(super) fn remove_one(&mut self, owner: Player, kinds: u16) {
        let seat = owner.index();
        self.present[seat] &= !kinds | self.duplicate[seat];
    }
}

pub(super) fn graveyard_card_types_in_world<W: CharacteristicWorld + ?Sized>(
    world: &W,
) -> GraveyardCardTypes {
    ability_evaluation::during_visit(world, || {
        ability_evaluation::graveyard_card_types(world, || {
            let count = world.game().state.objects.len();
            record_graveyard_card_type_walk(count);
            let mut types = GraveyardCardTypes::default();
            for index in 0..count {
                let id = index as CardId;
                let card = world.object(id);
                if card.zone == Zone::Graveyard && card.is_card() {
                    let seat = card.owner.index();
                    let kinds = world.kinds(id);
                    types.duplicate[seat] |= types.present[seat] & kinds;
                    types.present[seat] |= kinds;
                }
            }
            types
        })
    })
}

const CONTROLLED_NONCREATURE_ARTIFACTS: CountFilter = CountFilter {
    exclude: CREATURE_KIND,
    ..CountFilter::controlled(ARTIFACT_KIND)
};

fn record_total_mana_value_walk(rows: usize) {
    legality_work::charge(rows);
    #[cfg(feature = "test-support")]
    TOTAL_MANA_VALUE_ROWS.set(TOTAL_MANA_VALUE_ROWS.get().saturating_add(rows));
}

#[cfg(feature = "test-support")]
const CONTROLLED_ARTIFACT_COUNT: CountFilter = CountFilter::controlled(16);

#[cfg(feature = "test-support")]
fn record_count_walk(filter: CountFilter, rows: usize) {
    const CONTROLLED_RAT_COUNT: CountFilter = CountFilter {
        kind: 0,
        subtype: Some("Rat"),
        ..CONTROLLED_ARTIFACT_COUNT
    };

    if filter.zone == CountZone::Graveyard {
        GRAVEYARD_COUNT_ROWS.set(GRAVEYARD_COUNT_ROWS.get() + rows);
    }

    const CONTROLLED_PIRATE_COUNT: CountFilter = CountFilter {
        subtype: Some("Pirate"),
        ..CONTROLLED_RAT_COUNT
    };

    if (CountFilter {
        other: false,
        ..filter
    }) == CONTROLLED_PIRATE_COUNT
    {
        CONTROLLED_PIRATE_COUNT_ROWS.set(CONTROLLED_PIRATE_COUNT_ROWS.get() + rows);
    }
    if filter == CONTROLLED_ARTIFACT_COUNT {
        CONTROLLED_ARTIFACT_COUNT_ROWS.set(CONTROLLED_ARTIFACT_COUNT_ROWS.get() + rows);
    }
    if (CountFilter {
        other: false,
        ..filter
    }) == CONTROLLED_RAT_COUNT
    {
        CONTROLLED_RAT_COUNT_ROWS.set(CONTROLLED_RAT_COUNT_ROWS.get() + rows);
    }
}

/// CR 700.5a. Read the layer-one definitions and controller, before changes to
/// card types or abilities. Calling a layer-six query here would recurse through
/// the type of the very God whose devotion is being calculated.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn devotion_in_world<W: CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
    colors: u8,
) -> u64 {
    if matches!(
        world.layer_owner(),
        Some(ability_evaluation::LayerOwner::Cast { .. })
    ) {
        // An off-battlefield cast departure leaves all printed battlefield mana symbols intact.
        let board = world.game();
        return ability_evaluation::during_visit(board, || {
            devotion_of_battlefield(board, player, colors)
        });
    }
    devotion_of_battlefield(world, player, colors)
}

fn devotion_of_battlefield<W: CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
    colors: u8,
) -> u64 {
    ability_evaluation::devotion(world, player, colors, || {
        let rows = world.game().state.objects.len();
        legality_work::charge(rows);
        #[cfg(feature = "test-support")]
        DEVOTION_ROWS.set(DEVOTION_ROWS.get().saturating_add(rows));
        let prospective = world.prospective_entrant();
        let mut total = 0;
        for index in 0..world.game().state.objects.len() {
            let id = index as CardId;
            let object = world.object(id);
            if object.zone != Zone::Battlefield
                || object.controller != player
                || prospective == Some(id)
                || world.face_down(id)
            {
                continue;
            }
            for group in object.card.static_ability_groups() {
                for fragment in group.fragments {
                    if let crate::cards::StaticAbilityFragment::DevotionIncrease(amount) = *fragment
                        && entry_modes::group_enabled(world, world.reference(id), group)
                    {
                        total += u64::from(amount);
                    }
                }
            }
            let recipe = world.recipe(id);
            if recipe.exceptions.has_no_mana_cost() {
                continue;
            }
            // A lower merged component contributes abilities but no symbols.
            let top = recipe.top();
            if let Some(room) = top.room()
                && let Some(doors) = rooms::doors(world, id)
            {
                total += doors
                    .active_halves(room)
                    .map(|half| half.mana_symbols_of_colors(colors))
                    .sum::<u64>();
            } else {
                total += top.mana_symbols_of_colors(colors);
            }
        }
        total
    })
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn party_size<W: CharacteristicWorld + ?Sized>(world: &W, player: Player) -> u32 {
    // Each bit represents a reachable subset of the four roles. The third
    // column selects subsets that do not already use the corresponding role.
    const ROLES: [(&str, u32, u16); 4] = [
        ("Cleric", 1, 0x5555),
        ("Rogue", 2, 0x3333),
        ("Warrior", 4, 0x0f0f),
        ("Wizard", 8, 0x00ff),
    ];
    let mut reachable = 1u16;
    for index in 0..world.game().state.objects.len() {
        let id = index as CardId;
        let object = world.object(id);
        if object.zone != Zone::Battlefield
            || object.controller != player
            || world.kinds(id) & 1 == 0
        {
            continue;
        }

        let subtypes = world.subtypes(id);
        let definition = world.definition(id);
        // Extend only earlier assignments so this creature fills at most one role.
        let before = reachable;
        for (subtype, role, without_role) in ROLES {
            if subtypes.has(definition, subtype) {
                reachable |= (before & without_role) << role;
            }
        }
        if reachable & (1 << 15) != 0 {
            return 4;
        }
    }

    let mut maximum = 0;
    while reachable != 0 {
        maximum = maximum.max(reachable.trailing_zeros().count_ones());
        reachable &= reachable - 1;
    }
    maximum
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn land_counts_in_world<W: CharacteristicWorld + ?Sized>(world: &W) -> [usize; 2] {
    let mut counts = [0; 2];
    for index in 0..world.game().state.objects.len() {
        let id = index as CardId;
        let object = world.object(id);
        if object.zone == Zone::Battlefield && world.kinds(id) & 2 != 0 {
            counts[object.controller.index()] += 1;
        }
    }
    counts
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn nonbasic_lands_in_world<W: CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
    relation: CastRelation,
) -> usize {
    (0..world.game().state.objects.len())
        .map(|id| id as CardId)
        .filter(|&id| {
            let object = world.object(id);
            object.zone == Zone::Battlefield
                && relation.matches(player, object.controller)
                && world.kinds(id) & 2 != 0
                && !world.definition(id).is_basic_land()
        })
        .count()
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn owned_exile_with_flashback(
        &self,
        player: Player,
        reference: ObjectRef,
        card: &Object,
    ) -> bool {
        card.zone == Zone::Exile
            && card.is_card()
            && card.owner == player
            && !self.exiled_face_down(reference)
            && card.card.flashback_cost().is_some()
            && card.card.flashback_condition().is_none()
    }

    pub(super) fn count_object_matches(
        filter: CountFilter,
        source: ObjectRef,
        owner: Player,
        id: CardId,
        o: &Object,
        subtypes: &impl Fn(CardId) -> GrantedSubtypes,
        kinds: &impl Fn(CardId, &Object) -> u16,
    ) -> bool {
        let zone = match filter.zone {
            CountZone::Battlefield => Zone::Battlefield,
            CountZone::Graveyard => Zone::Graveyard,
            CountZone::Exile => Zone::Exile,
        };
        let related_player = if zone == Zone::Battlefield {
            o.controller
        } else {
            o.owner
        };
        o.zone == zone
            && filter.relation.matches(owner, related_player)
            && (!filter.other
                || ObjectRef {
                    card: id,
                    generation: o.generation,
                } != source)
            && (!filter.cards_only || o.is_card())
            && (filter.kind == 0 || kinds(id, o) & filter.kind != 0)
            && (filter.exclude == 0 || kinds(id, o) & filter.exclude == 0)
            && filter.subtype.is_none_or(|s| subtypes(id).has(o.card, s))
            && (!filter.basic || (kinds(id, o) & 2 != 0 && o.card.is_basic_land()))
    }
    pub(super) fn exact_source_matches_count<W: CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        inclusive: CountFilter,
        source: ObjectRef,
        owner: Player,
    ) -> bool {
        let id = source.card;
        (id as usize) < self.state.objects.len() && {
            let object = world.object(id);
            object.generation == source.generation
                && Self::count_object_matches(
                    inclusive,
                    source,
                    owner,
                    id,
                    object,
                    &|id| world.subtypes(id),
                    &|id, _| world.kinds(id),
                )
        }
    }

    pub(super) fn count_filter_in_world<W: CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        filter: CountFilter,
        source: ObjectRef,
        owner: Player,
    ) -> i128 {
        // Share the inclusive count. An "other" filter removes the exact source
        // only if it still contributes to the same live filter.
        let share = matches!(filter.zone, CountZone::Battlefield | CountZone::Graveyard);
        let inclusive = if share {
            CountFilter {
                other: false,
                ..filter
            }
        } else {
            filter
        };
        let count = || {
            #[cfg(feature = "test-support")]
            record_count_walk(inclusive, self.state.objects.len());
            #[cfg(feature = "test-support")]
            if share && inclusive.zone == CountZone::Battlefield && inclusive.basic {
                BASIC_LAND_COUNT_ROWS.set(BASIC_LAND_COUNT_ROWS.get() + self.state.objects.len());
            }
            let subtypes = |id| world.subtypes(id);
            let kinds = |id, _: &Object| world.kinds(id);
            self.state
                .objects
                .iter()
                .enumerate()
                .filter(|&(id, _)| {
                    let id = id as CardId;
                    Self::count_object_matches(
                        inclusive,
                        source,
                        owner,
                        id,
                        world.object(id),
                        &subtypes,
                        &kinds,
                    )
                })
                .count()
        };
        let count = if share {
            ability_evaluation::filtered_count(world, inclusive, owner, None, count)
        } else {
            count()
        };
        count as i128
            - i128::from(
                share
                    && filter.other
                    && self.exact_source_matches_count(world, inclusive, source, owner),
            )
    }

    fn noncreature_artifact_mana_value<W: CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        controller: Player,
    ) -> i128 {
        // A cast departure moves one card from an off-battlefield zone onto
        // the stack. The battlefield objects and their layer-four type and
        // mana-value inputs agree across these proposals. A payment or entry
        // projection can change them and owns a separate cache.
        if matches!(
            world.layer_owner(),
            Some(ability_evaluation::LayerOwner::Cast { .. })
        ) {
            self.noncreature_artifact_mana_value_in_world(self, controller)
        } else {
            self.noncreature_artifact_mana_value_in_world(world, controller)
        }
    }

    fn noncreature_artifact_mana_value_in_world<W: CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        controller: Player,
    ) -> i128 {
        ability_evaluation::during_visit(world, || {
            ability_evaluation::noncreature_artifact_mana_values(world, || {
                record_total_mana_value_walk(self.state.objects.len());
                let mut totals = [0i128; 2];
                for id in 0..self.state.objects.len() {
                    let id = id as CardId;
                    let object = world.object(id);
                    if object.zone == Zone::Battlefield
                        && world.kinds(id) & (ARTIFACT_KIND | CREATURE_KIND) == ARTIFACT_KIND
                    {
                        let total = &mut totals[object.controller.index()];
                        *total = total
                            .checked_add(i128::from(world.mana_value(id)))
                            .capacity("total mana value exhausted");
                    }
                }
                totals
            })[controller.index()]
        })
    }

    pub(super) fn stat_value(&self, value: StatValue, source: ObjectRef, owner: Player) -> i128 {
        self.stat_value_in_world(self, value, source, owner)
    }

    pub(super) fn stat_value_in_world<W: CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        value: StatValue,
        source: ObjectRef,
        owner: Player,
    ) -> i128 {
        self.stat_with_craft_power(world, value, source, owner, &|| {
            self.craft_material_power(world, source)
        })
    }
    /// A crafted permanent can read the printed power of its exiled
    /// materials. An exiled card has no craft links of its own.
    pub(super) fn stat_with_craft_power<W: CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        value: StatValue,
        source: ObjectRef,
        owner: Player,
        craft_power: &dyn Fn() -> i128,
    ) -> i128 {
        let words = self
            .state
            .objects
            .get(source.card as usize)
            .map(|_| world.object(source.card))
            .filter(|object| object.generation == source.generation)
            .map_or_else(TextChanges::default, |object| object.text_changes);
        self.stat_with_words(world, value, source, owner, craft_power, words)
    }

    pub(super) fn stat_with_words<W: CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        value: StatValue,
        source: ObjectRef,
        owner: Player,
        craft_power: &dyn Fn() -> i128,
        words: TextChanges,
    ) -> i128 {
        self.stat_value_with(
            world,
            value,
            source,
            owner,
            craft_power,
            words,
            &|| {
                self.state.objects.iter().enumerate().map(|(id, _)| {
                    let id = id as CardId;
                    (id, world.object(id))
                })
            },
            &|id| world.subtypes(id),
            &|id, _| world.kinds(id),
            &|id| world.name(id),
            &|id| world.colors(id),
            &|id| world.legendary(id),
            &|id| world.mana_value(id),
            &|id, kind| world.counter_count(id, kind),
            &|id| world.counter_amounts(id).has_any(),
        )
    }
    /// The same earlier-layer evaluator serves concrete state and a borrowed
    /// counterfactual object overlay. Craft power reads exiled printed power
    /// and all-zone characteristic definitions without battlefield derived stats.
    #[allow(clippy::too_many_arguments)] // explicit borrowed type and object overlays
    fn stat_value_with<'a, F, I, W>(
        &self,
        world: &W,
        value: StatValue,
        source: ObjectRef,
        owner: Player,
        craft_power: &dyn Fn() -> i128,
        words: TextChanges,
        objects: &F,
        subtypes: &impl Fn(CardId) -> GrantedSubtypes,
        kinds: &impl Fn(CardId, &Object) -> u16,
        names: &impl Fn(CardId) -> &'static str,
        colors: &impl Fn(CardId) -> u8,
        legendary: &impl Fn(CardId) -> bool,
        mana_value: &impl Fn(CardId) -> u64,
        counter_count: &impl Fn(CardId, CounterKind) -> u64,
        has_counters: &impl Fn(CardId) -> bool,
    ) -> i128
    where
        F: Fn() -> I,
        I: Iterator<Item = (CardId, &'a Object)>,
        W: CharacteristicWorld + ?Sized,
    {
        // The source can also be an individual recipient of a group bonus.
        // Use its exact entry in this world, including prospective changes.
        let source_object = || {
            self.state
                .objects
                .get(source.card as usize)
                .map(|_| world.object(source.card))
                .filter(|object| object.generation == source.generation)
        };
        linear::stat(value, |value| {
            let value = words.stat_leaf(value);
            match value {
            StatValue::Devotion(color) => {
                i128::from(devotion_in_world(world, owner, 1 << color.index()))
            }
            StatValue::PartySize => i128::from(party_size(world, owner)),
            StatValue::ControlledColorlessCreatures => {
                ability_evaluation::colorless_creatures(world)[owner.index()] as i128
            }
            StatValue::OtherControlledColorlessCreatures => {
                // Share the board count across providers but exclude only this
                // generation, even when evaluating a trigger after a blink.
                let count = ability_evaluation::colorless_creatures(world)[owner.index()];
                let includes_source = source_object().is_some_and(|object| {
                    object.zone == Zone::Battlefield
                        && object.controller == owner
                        && kinds(source.card, object) & CREATURE_KIND != 0
                        && colors(source.card) == 0
                });
                (count - usize::from(includes_source)) as i128
            }
            StatValue::ControlledCreatureKeywordCount(keyword)
            | StatValue::OtherControlledCreatureKeywordCount(keyword) => objects()
                .filter(|&(id, object)| {
                    object.zone == Zone::Battlefield
                        && object.controller == owner
                        && (!matches!(value, StatValue::OtherControlledCreatureKeywordCount(_))
                            || world.reference(id) != source)
                        && kinds(id, object) & 1 != 0
                        && world.effective_keywords(id).contains(keyword)
                })
                .count()
                as i128,
            StatValue::ControlledAurasOnCreatures => {
                legality_work::rows(world.attachment_sources()).iter().filter(|&&id| {
                    let aura = world.object(id);
                    aura.zone == Zone::Battlefield
                        && aura.controller == owner
                        && world.is_aura(id)
                        && aura.attached_to.is_some_and(|target| {
                            world.attachment_link(world.reference(id), target)
                                && kinds(target.card, world.object(target.card)) & 1 != 0
                        })
                }).count() as i128
            }
            StatValue::ControlledEnchantedCreatures => {
                // Multiple Auras on one creature count once.
                let mut seen = linear::IdSet::default();
                legality_work::charge(world.attachment_sources().len());
                world.attachment_sources().iter().filter(|&&id| {
                    let aura = world.object(id);
                    aura.zone == Zone::Battlefield && world.is_aura(id)
                    && aura.attached_to.is_some_and(|target| {
                        let object = world.object(target.card);
                        object.zone == Zone::Battlefield && object.controller == owner
                            && world.reference(target.card) == target
                            && seen.insert(target.card)
                            && kinds(target.card, object) & 1 != 0
                    })
                }).count() as i128
            }
            StatValue::ControlledCreaturePowerAtMost { maximum, other } => {
                let mut count = 0;
                world.visit_controlled_creature_stats(owner, other.then_some(source), &mut |stats| {
                    count += i128::from(stats.power <= i128::from(maximum));
                });
                count
            }
            StatValue::ControlledCreaturesWithToughnessGreaterThanPower => {
                let mut count = 0;
                world.visit_controlled_creature_stats(owner, None, &mut |stats| {
                    count += i128::from(stats.toughness > stats.power);
                });
                count
            }
            StatValue::ControlledTotalCreaturePower | StatValue::ControlledTotalCreatureToughness => {
                // Sum signed stats before flooring a nonnegative cost or amount.
                let mut total = 0i128;
                world.visit_controlled_creature_stats(owner, None, &mut |stats| {
                    let n = if value == StatValue::ControlledTotalCreaturePower {
                        stats.power
                    } else {
                        stats.toughness
                    };
                    total = total.checked_add(n).capacity("aggregate creature stat exhausted");
                });
                total
            }
            StatValue::ControlledCreaturePowerAtLeast { minimum, other } => world
                .controlled_creature_power_at_least(owner, other.then_some(source), minimum)
                as i128,
            StatValue::CardsDiscardedThisTurn => {
                i128::from(self.state.players[owner.index()].cards_discarded_this_turn)
            }
            StatValue::CyclingCardsInGraveyard => {
                ability_evaluation::cycling_cards_in_graveyard(world, owner, || {
                    objects()
                        .filter(|&(id, object)| {
                            object.owner == owner
                                && object.zone == Zone::Graveyard
                                && object.is_card()
                                && world.definition(id).has_cycling()
                                && world.printed_abilities_available(id)
                        })
                        .count()
                }) as i128
            }
            StatValue::GreatestCreatureCardPowerInGraveyard => objects()
                .filter(|&(id, object)| {
                    object.owner == owner
                        && object.zone == Zone::Graveyard
                        && object.is_card()
                        && kinds(id, object) & 1 != 0
                })
                .map(|(id, _)| world.power(id))
                .max()
                .unwrap_or(0)
                .max(0),
            StatValue::ControlledNonlandNontokenSharedName => {
                let mut seen = std::collections::BTreeSet::new();
                i128::from(objects().any(|(id, object)| {
                    if object.zone != Zone::Battlefield
                        || object.controller != owner
                        || world.is_token(id)
                        || kinds(id, object) & 2 != 0
                    {
                        return false;
                    }
                    let keys = names(id)
                        .split(" // ")
                        .filter(|name| !name.is_empty())
                        .map(crate::card_names::comparison_key);
                    if keys.clone().any(|name| seen.contains(name)) {
                        return true;
                    }
                    seen.extend(keys);
                    false
                }))
            }
            StatValue::SourceColorCountMatches(count) => i128::from(
                world.reference(source.card) == source && count.matches(colors(source.card)),
            ),
            StatValue::AttachedToPlayerWithSubtype(subtype) => world
                .attachment_sources()
                .iter()
                .filter(|&&id| {
                    let object = world.object(id);
                    object.zone == Zone::Battlefield
                        && object.attached_to_player == Some(owner)
                        && subtypes(id).has(object.card, subtype)
                })
                .count() as i128,
            StatValue::AttachedPermanentIsLegendary => i128::from(
                world
                    .object(source.card)
                    .attached_to
                    .is_some_and(|recipient| {
                        world.attachment_link(source, recipient) && legendary(recipient.card)
                    }),
            ),
            StatValue::AttachedPermanentOfKinds(mask) => i128::from(
                world
                    .object(source.card)
                    .attached_to
                    .is_some_and(|recipient| {
                        world.attachment_link(source, recipient)
                            && kinds(recipient.card, world.object(recipient.card)) & mask != 0
                    }),
            ),
            StatValue::ControlsCommanderOfKinds(mask) => i128::from(objects().any(|(id, o)| {
                o.zone == Zone::Battlefield
                    && o.controller == owner
                    && kinds(id, o) & mask != 0
                    && self.is_commander(o.owner, world.reference(id))
            })),
            StatValue::ControlsCreatureNamed(name) => i128::from(objects().any(|(id, o)| {
                o.zone == Zone::Battlefield
                    && o.controller == owner
                    && kinds(id, o) & 1 != 0
                    && crate::card_names::same_name(names(id), name)
            })),
            StatValue::AttachedPermanentIsCreature => i128::from(
                world
                    .object(source.card)
                    .attached_to
                    .is_some_and(|recipient| {
                        world.attachment_link(source, recipient)
                            && kinds(recipient.card, world.object(recipient.card)) & 1 != 0
                    }),
            ),
            StatValue::AttachedPermanentHasColor(color) => i128::from(
                world
                    .object(source.card)
                    .attached_to
                    .is_some_and(|recipient| {
                        world.attachment_link(source, recipient)
                            && world.colors(recipient.card) & (1 << color.index()) != 0
                    }),
            ),
            StatValue::AttachedPermanentHasSubtype(name) => i128::from(
                world
                    .object(source.card)
                    .attached_to
                    .is_some_and(|recipient| {
                        world.attachment_link(source, recipient)
                            && subtypes(recipient.card).has(world.object(recipient.card).card, name)
                    }),
            ),
            StatValue::UnspentMana => {
                i128::try_from(world.unspent_mana(owner)).unwrap_or(i128::MAX)
            }
            StatValue::UnlockedRoomDoors => rooms::door_names(world, owner).count() as i128,
            StatValue::DifferentUnlockedRoomNames => rooms::door_names(world, owner)
                .map(crate::card_names::comparison_key)
                .collect::<std::collections::BTreeSet<_>>()
                .len() as i128,
            StatValue::CreatureEntriesThisTurn { other } => {
                self.creature_entries_this_turn(owner, source, other)
            }
            StatValue::OtherSubtypeEnteredThisTurn(subtype) => {
                i128::from(world.another_permanent_of_subtype_entered(owner, source, subtype))
            }
            StatValue::DistinctOwnDeclaredAttackersThisTurn => {
                self.distinct_declared_attackers(owner, None) as i128
            }
            StatValue::DeclaredAttackersThisTurn => {
                self.declared_attackers_this_turn(owner) as i128
            }
            StatValue::ElementsBentThisTurn => i128::from(
                self.state.players[owner.index()]
                    .turn_facts
                    .bent_elements
                    .count_ones(),
            ),
            StatValue::DistinctDeclaredAttackersThisTurn => {
                self.state.attacked_this_turn.len() as i128
            }
            StatValue::DeclaredSubtypeAttackersThisTurn(subtype) => {
                self.declared_subtype_attackers(owner, subtype) as i128
            }
            StatValue::SourceAttackedBattleThisTurn => {
                i128::from(self.declared_attack_against_battle_this_turn(source))
            }
            StatValue::SourceAttackDeclarationsThisTurn => {
                self.source_attack_declarations_this_turn(source) as i128
            }
            StatValue::LandsEnteredThisTurn => i128::from(world.lands_entered_this_turn(owner)),
            StatValue::ArtifactEnteredThisTurn => i128::from(
                self.state.players[owner.index()]
                    .turn_facts
                    .artifact_entered,
            ),
            StatValue::ArtifactEntriesThisTurn => {
                i128::from(world.zone_change_turn_history().artifact_entries[owner.index()])
            }
            StatValue::NamedCounterRemovedOrPermanentSentToGraveyard(kind) => {
                let history = world.zone_change_turn_history();
                i128::from(
                    (history.removed_named_counters[owner.index()]
                        | history.graveyard_permanent_named_counters)
                        & kind.history_bit()
                        != 0,
                )
            }
            StatValue::SourceEnteredUnderYourControlThisTurn => {
                i128::from(world.entry_controller_this_turn(source) == Some(owner))
            }
            StatValue::SourceEnteredThisTurn => i128::from(world.entered_this_turn(source)),
            StatValue::SourceClassLevelAtLeast(level) => i128::from(source_object().is_some_and(|object| {
                object.zone == Zone::Battlefield && object.class_level >= level
            })),
            StatValue::SourceHasNotDealtCombatDamage => i128::from(
                source_object().is_some_and(|object| !object.incarnation_history.dealt_combat_damage()),
            ),
            StatValue::SourceHasNotDealtDamage => i128::from(
                source_object().is_some_and(|object| !object.incarnation_history.dealt_damage()),
            ),
            StatValue::SourceMonstrous => i128::from(source_object().is_some_and(|object| {
                object.zone == Zone::Battlefield && object.incarnation_history.monstrous()
            })),
            StatValue::SourceRenowned => i128::from(source_object().is_some_and(|object| {
                object.zone == Zone::Battlefield && object.incarnation_history.renowned()
            })),
            StatValue::MulticoloredPermanentsYouControl => objects()
                .filter(|(id, object)| {
                    object.zone == Zone::Battlefield
                        && object.controller == owner
                        && colors(*id).count_ones() >= 2
                })
                .count() as i128,
            StatValue::CounterBearingCreatures | StatValue::CounterBearingPermanents => objects()
                .filter(|(id, object)| {
                    object.zone == Zone::Battlefield
                        && object.controller == owner
                        && (value == StatValue::CounterBearingPermanents
                            || kinds(*id, object) & 1 != 0)
                        && has_counters(*id)
                })
                .count()
                as i128,
            StatValue::ControlsEachPermanentType(required) => {
                let mut found = 0;
                for (id, object) in objects() {
                    if object.zone == Zone::Battlefield && object.controller == owner {
                        found |= kinds(id, object);
                        if found & required == required {
                            break;
                        }
                    }
                }
                i128::from(found & required == required)
            }
            StatValue::ControlsSnowLandSubtype(subtype) => {
                i128::from(objects().any(|(id, object)| {
                    object.zone == Zone::Battlefield
                        && object.controller == owner
                        && kinds(id, object) & 2 != 0
                        && world.snow(id)
                        && subtypes(id).has(world.definition(id), subtype)
                }))
            }
            StatValue::ControlledSnow(allowed) | StatValue::OtherControlledSnow(allowed) => {
                objects()
                    .filter(|(id, object)| {
                        object.zone == Zone::Battlefield
                            && object.controller == owner
                            && (!matches!(value, StatValue::OtherControlledSnow(_))
                                || world.reference(*id) != source)
                            && (allowed == 0 || kinds(*id, object) & allowed != 0)
                            && world.snow(*id)
                    })
                    .count() as i128
            }
            StatValue::AnyCreatureHasCounter(kind) => {
                i128::from(world.any_creature_has_counter(kind))
            }
            StatValue::OpposingPermanentsWithCounter(kind) => {
                live_counters::permanents_with_counter(world, owner.other(), kind).count() as i128
            }
            StatValue::ControlledCreaturesWithCounter(kind)
            | StatValue::OtherControlledCreaturesWithCounter(kind)
            | StatValue::ControlledLandsWithCounter(kind)
            | StatValue::ControlledPermanentsWithCounter(kind) => {
                #[cfg(feature = "test-support")]
                if matches!(value, StatValue::ControlledCreaturesWithCounter(_)
                    | StatValue::OtherControlledCreaturesWithCounter(_)) {
                    characteristic_query::record_creature_stat_walk();
                }
                let required = match value {
                    StatValue::ControlledCreaturesWithCounter(_)
                    | StatValue::OtherControlledCreaturesWithCounter(_) => 1,
                    StatValue::ControlledLandsWithCounter(_) => 2,
                    _ => 0,
                };
                objects()
                    .filter(|&(id, object)| {
                        object.zone == Zone::Battlefield
                            && object.controller == owner
                            && (required == 0 || kinds(id, object) & required != 0)
                            && (!matches!(value, StatValue::OtherControlledCreaturesWithCounter(_))
                                || world.reference(id) != source)
                            && counter_count(id, kind) > 0
                    })
                    .count() as i128
            }
            StatValue::ControlledLandCounters(kind)
            | StatValue::ControlledPermanentCounters { kind, .. } => {
                let required = match value {
                    StatValue::ControlledPermanentCounters { kinds, .. } => kinds,
                    _ => 2,
                };
                objects()
                    .filter(|&(id, object)| {
                        object.zone == Zone::Battlefield
                            && object.controller == owner
                            && kinds(id, object) & required != 0
                    })
                    .map(|(id, _)| i128::from(counter_count(id, kind)))
                    .sum()
            }
            StatValue::ControlledCreatureCountersExceptEnchanted(kind) => {
                if !case::is_live(world, source) {
                    return 0;
                }
                let enchanted = world.object(source.card).attached_to;
                objects()
                    .filter(|&(id, object)| {
                        object.zone == Zone::Battlefield
                            && object.controller == owner
                            && kinds(id, object) & 1 != 0
                            && Some(world.reference(id)) != enchanted
                    })
                    .map(|(id, _)| i128::from(counter_count(id, kind)))
                    .sum()
            }
            StatValue::ControlledCreatureCounterTotal => objects()
                .filter(|&(id, object)| {
                    object.zone == Zone::Battlefield
                        && object.controller == owner
                        && kinds(id, object) & 1 != 0
                })
                .map(|(id, _)| {
                    i128::try_from(world.counter_amounts(id).total())
                        .capacity("creature counter total exhausted")
                })
                .sum(),
            StatValue::DistinctCreatureCounterKinds => {
                // No allocation or source-owned counter copy, including sparse kinds.
                let mut present = [false; CounterKind::ALL.len()];
                for (id, object) in objects() {
                    if object.zone != Zone::Battlefield
                        || object.controller != owner
                        || kinds(id, object) & 1 == 0
                        || !has_counters(id)
                    {
                        continue;
                    }
                    for (index, kind) in CounterKind::ALL.into_iter().enumerate() {
                        present[index] |= counter_count(id, kind) != 0;
                    }
                }
                present.into_iter().filter(|present| *present).count() as i128
            }
            StatValue::ControlledTransformedPermanents => objects()
                .filter(|&(id, object)| object.controller == owner && world.is_transformed(id))
                .count() as i128,
            StatValue::ControlledTwoColorPairs => {
                let pairs = objects()
                    .filter(|(_, object)| {
                        object.zone == Zone::Battlefield && object.controller == owner
                    })
                    .map(|(id, _)| colors(id))
                    .filter(|color| color.count_ones() == 2)
                    .fold(0u32, |pairs, color| pairs | (1 << color));
                i128::from(pairs.count_ones())
            }
            StatValue::DistinctControlledPlaneswalkerTypes => {
                let mut distinct = std::collections::BTreeSet::new();
                for (id, object) in objects() {
                    if object.zone != Zone::Battlefield
                        || object.controller != owner
                        || kinds(id, object) & 64 == 0
                    {
                        continue;
                    }
                    let live = subtypes(id);
                    for &subtype in subtypes::PLANESWALKER_TYPES {
                        if live.has(object.card, subtype) {
                            distinct.insert(subtype);
                        }
                    }
                }
                i128::try_from(distinct.len()).capacity("planeswalker type count exhausted")
            }
            StatValue::Fixed(n) => i128::from(n),
            StatValue::HasEnduringStory => i128::from(world.has_enduring_story(owner)),
            StatValue::HasCitysBlessing => i128::from(world.has_citys_blessing(owner)),
            StatValue::SourceTotalCounters => source_object().map_or(0, |_| {
                CounterKind::ALL
                    .into_iter()
                    .map(|kind| i128::from(counter_count(source.card, kind)))
                    .sum()
            }),
            StatValue::SourceCounters(kind) => source_object()
                .map_or(0, |_| i128::from(counter_count(source.card, kind))),
            StatValue::DistinctControlledCreaturePowers => {
                world.distinct_controlled_creature_powers(owner) as i128
            }
            StatValue::ControlledCreaturesOrVehicles => objects()
                .filter(|&(id, object)| {
                    object.zone == Zone::Battlefield
                        && object.controller == owner
                        && (kinds(id, object) & 1 != 0 || subtypes(id).has(object.card, "Vehicle"))
                })
                .count() as i128,
            StatValue::LegendaryCreaturesYouControl
            | StatValue::LegendaryCreaturesOrPlaneswalkersYouControl
            | StatValue::OtherLegendaryCreaturesYouControl => {
                #[cfg(feature = "test-support")]
                if value == StatValue::LegendaryCreaturesYouControl {
                    characteristic_query::record_creature_stat_walk();
                }
                let matching_kinds = match value {
                    StatValue::LegendaryCreaturesOrPlaneswalkersYouControl => 1 | PLANESWALKER_KIND,
                    _ => 1,
                };
                objects()
                    .filter(|(id, object)| {
                        object.zone == Zone::Battlefield
                            && object.controller == owner
                            && (value != StatValue::OtherLegendaryCreaturesYouControl
                                || ObjectRef {
                                    card: *id,
                                    generation: object.generation,
                                } != source)
                            && kinds(*id, object) & matching_kinds != 0
                            && legendary(*id)
                    })
                    .count() as i128
            }
            StatValue::OwnedPermanentsOpponentsControl => objects()
                .filter(|(_, object)| {
                    object.zone == Zone::Battlefield
                        && object.owner == owner
                        && object.controller != owner
                })
                .count() as i128,
            StatValue::ControlledPermanentsOpponentsOwn => objects()
                .filter(|(_, object)| {
                    object.zone == Zone::Battlefield
                        && object.controller == owner
                        && object.owner != owner
                })
                .count() as i128,
            StatValue::TappedCount(filter) | StatValue::UntappedCount(filter) => {
                let tapped = matches!(value, StatValue::TappedCount(_));
                objects()
                    .filter(|&(id, o)| {
                        o.tapped == tapped
                            && Self::count_object_matches(
                                filter, source, owner, id, o, subtypes, kinds,
                            )
                    })
                    .count() as i128
            }
            StatValue::SourceBlockingCreatureCount => {
                let game = world.game();
                if source.card as usize >= game.state.objects.len()
                    || !case::is_live(world, source)
                    || !world.attacking(source.card)
                {
                    return 0;
                }
                let attacker = world.object(source.card);
                if attacker.controller != game.state.objects[source.card as usize].controller
                    || kinds(source.card, attacker) & 1 == 0
                {
                    return 0;
                }
                ability_evaluation::declared_blockers(game, source)
                    .filter(|&blocker| {
                        let object = world.object(blocker.card);
                        case::is_live(world, blocker)
                            && object.controller
                                == game.state.objects[blocker.card as usize].controller
                            && kinds(blocker.card, object) & 1 != 0
                    })
                    .count() as i128
            }
            StatValue::SourceEnchanted => {
                i128::from(case::is_live(world, source) && world.enchanted(source.card))
            }
            StatValue::SourceAuraCount
            | StatValue::SourceEquipmentCount
            | StatValue::SourceAuraOrEquipmentCount => {
                if source.card as usize >= world.game().state.objects.len()
                    || !case::is_live(world, source)
                {
                    return 0;
                }
                ability_evaluation::attached_objects(world, source)
                    .filter(|&id| {
                        if value == StatValue::SourceAuraCount {
                            return world.is_aura(id);
                        }
                        let card = world.object(id).card;
                        let types = subtypes(id);
                        types.has(card, "Equipment")
                            || value == StatValue::SourceAuraOrEquipmentCount
                                && types.has(card, "Aura")
                    })
                    .count() as i128
            }
            StatValue::NamedEquipmentOnControlledCreature(name) => {
                i128::from(objects().any(|(id, equipment)| {
                    if equipment.zone != Zone::Battlefield
                        || !crate::card_names::same_name(names(id), name)
                        || kinds(id, equipment) & 16 == 0
                        || !subtypes(id).has(equipment.card, "Equipment")
                    {
                        return false;
                    }
                    equipment.attached_to.is_some_and(|recipient| {
                        objects().any(|(id, object)| {
                            id == recipient.card
                                && object.generation == recipient.generation
                                && object.zone == Zone::Battlefield
                                && object.controller == owner
                                && kinds(id, object) & 1 != 0
                        })
                    })
                }))
            }
            StatValue::GreatestPlayerCreatureCount => {
                let mut counts = [0i128; 2];
                for (id, object) in objects() {
                    if object.zone == Zone::Battlefield && kinds(id, object) & 1 != 0 {
                        counts[object.controller.index()] += 1;
                    }
                }
                counts[0].max(counts[1])
            }
            StatValue::PlayerDamageReceivedThisTurn => {
                i128::try_from(world.damage_turn(owner).received_total)
                    .capacity("player damage total exceeds stat representation")
            }
            StatValue::EquippedCreatureEquipmentCount => {
                let Some((id, equipment)) = objects().find(|(id, object)| {
                    *id == source.card
                        && object.generation == source.generation
                        && object.zone == Zone::Battlefield
                }) else {
                    return 0;
                };
                let Some(recipient) = equipment.attached_to.filter(|_| {
                    kinds(id, equipment) & 16 != 0 && subtypes(id).has(equipment.card, "Equipment")
                }) else {
                    return 0;
                };
                if !objects().any(|(id, object)| {
                    id == recipient.card
                        && object.generation == recipient.generation
                        && object.zone == Zone::Battlefield
                        && kinds(id, object) & 1 != 0
                }) {
                    return 0;
                }
                objects()
                    .filter(|(id, object)| {
                        object.zone == Zone::Battlefield
                            && object.attached_to == Some(recipient)
                            && kinds(*id, object) & 16 != 0
                            && subtypes(*id).has(object.card, "Equipment")
                    })
                    .count() as i128
            }
            StatValue::ControllerDomain => {
                let mut mask = 0u8;
                for (id, object) in objects() {
                    if object.zone != Zone::Battlefield
                        || object.controller != owner
                        || kinds(id, object) & 2 == 0
                    {
                        continue;
                    }
                    let types = subtypes(id);
                    for (bit, name) in ["Plains", "Island", "Swamp", "Mountain", "Forest"]
                        .iter()
                        .enumerate()
                    {
                        if types.has(object.card, name) {
                            mask |= 1 << bit;
                        }
                    }
                }
                i128::from(mask.count_ones())
            }
            StatValue::AnyPlayerHandSizeAtMost(maximum) => i128::from(
                world.hand_card_counts().into_iter().any(|size| size <= usize::from(maximum))
            ),
            StatValue::ControllerForetoldCards => self.foretold_count_in(world, owner),
            StatValue::ControllerHandSize | StatValue::OpponentHandSize => {
                let player = if value == StatValue::ControllerHandSize {
                    owner
                } else {
                    owner.other()
                };
                world.hand_card_counts()[player.index()] as i128
            }
            StatValue::MountOrVehicleEntriesThisTurn => {
                i128::from(self.state.players[owner.index()].mount_or_vehicle_entries_this_turn)
            }
            StatValue::NonlandEntriesThisTurn => {
                i128::from(self.state.players[owner.index()].nonland_permanents_entered_this_turn)
            }
            StatValue::ControlledCreatureDiedThisTurn => {
                i128::from(world.controlled_creatures_died(owner) > 0)
            }
            StatValue::ControlledCreaturesDiedThisTurn => {
                i128::from(world.controlled_creatures_died(owner))
            }
            StatValue::NonZombieCreatureDiedThisTurn => {
                i128::from(world.non_zombie_creature_died())
            }
            StatValue::CreatureNotNamedDiedThisTurn(name) => i128::from(
                world
                    .zone_change_turn_history()
                    .death_names
                    .creature_not_named_died(name),
            ),
            StatValue::CardLeftGraveyardThisTurn => i128::from(world.card_left_graveyard(owner)),
            StatValue::OpponentLostLifeThisTurn => i128::from(world.lost_life(owner.other())),
            StatValue::CardsLeftGraveyardThisTurn => {
                i128::from(world.graveyard_departure_count(owner))
            }
            StatValue::FoodSacrificedThisTurn => i128::from(world.food_sacrificed(owner)),
            StatValue::CluesSacrificedThisTurn => {
                i128::from(world.zone_change_turn_history().clue_sacrifices[owner.index()])
            }
            StatValue::SourceSuspected => {
                i128::from(world.reference(source.card) == source && world.suspected(source.card))
            }
            StatValue::ControlledSuspectedSubtype(subtype) => self
                .state
                .suspected
                .iter()
                .flat_map(|objects| objects.iter())
                .filter(|object| {
                    let id = object.card;
                    let live = world.object(id);
                    live.zone == Zone::Battlefield
                        && live.generation == object.generation
                        && live.controller == owner
                        && subtypes(id).has(world.definition(id), subtype)
                })
                .count() as i128,
            StatValue::ArtifactSacrificedThisTurn => {
                i128::from(world.zone_change_turn_history().artifact_sacrifices[owner.index()])
            }
            StatValue::CreatureCardsPutIntoGraveyardsThisTurn => world
                .zone_change_turn_history()
                .creature_card_arrivals
                .into_iter()
                .map(i128::from)
                .sum(),
            StatValue::OwnCreatureCardsPutIntoGraveyardThisTurn => {
                i128::from(world.zone_change_turn_history().creature_card_arrivals[owner.index()])
            }
            StatValue::ArtifactsPutIntoGraveyardsFromBattlefieldThisTurn => {
                i128::from(world.zone_change_turn_history().artifact_permanent_arrivals)
            }
            StatValue::DistinctControlledDamageSourcesThisTurn => {
                world.damage_turn(owner).sources.len() as i128
            }
            StatValue::OwnedExileCardsWithFlashback => objects()
                .filter(|&(id, card)| {
                    self.owned_exile_with_flashback(owner, world.reference(id), card)
                })
                .count() as i128,
            StatValue::OwnExiledAdventurerCard => i128::from(objects().any(|(id, object)| {
                object.zone == Zone::Exile
                    && object.owner == owner
                    && self.is_adventurer_card(id, object)
            })),
            StatValue::LargestGraveyard => {
                let mut counts = [0i128; 2];
                for (_, card) in objects() {
                    if card.zone == Zone::Graveyard && card.is_card() {
                        counts[card.owner.index()] += 1;
                    }
                }
                counts[0].max(counts[1])
            }
            StatValue::GraveyardInstantSorceryAdventure => {
                adventure::graveyard_instant_sorcery_adventure_count(
                    owner,
                    objects().map(|(_, object)| object),
                ) as i128
            }
            StatValue::AttachedToYourPermanent => {
                i128::from(steps::attached_to_player_permanent(world, source, owner))
            }
            StatValue::SourceWasCast => i128::from(
                world.reference(source.card) == source
                    && world.object(source.card).zone == Zone::Battlefield
                    && world.object(source.card).entered_from_cast_spell,
            ),
            StatValue::ControllerTurn => i128::from(self.state.active == owner),
            StatValue::ControllerGainedLife => i128::from(world.gained_life(owner)),
            StatValue::ControllerEndStep => {
                i128::from(self.state.step == Step::End && self.state.active == owner)
            }
            StatValue::CardsDrawnThisTurn => {
                i128::from(self.state.players[owner.index()].cards_drawn_this_turn)
            }
            StatValue::OpponentCardsDrawnThisTurn => {
                i128::from(self.state.players[owner.other().index()].cards_drawn_this_turn)
            }
            StatValue::CardsDrawnAfterFirstThisTurn => i128::from(
                self.state.players[owner.index()]
                    .cards_drawn_this_turn
                    .saturating_sub(1),
            ),
            StatValue::ControllerLibraryEmpty => i128::from(!objects().any(|(_, object)| {
                object.owner == owner && object.zone == Zone::Library && object.is_card()
            })),
            StatValue::AttackingCreatures => objects()
                .filter(|(id, o)| {
                    o.controller == owner
                        && o.zone == Zone::Battlefield
                        && kinds(*id, o) & 1 != 0
                        && world.attacking(*id)
                })
                .count() as i128,
            StatValue::AttackingSubtype(subtype) => objects()
                .filter(|(id, o)| {
                    o.controller == owner
                        && o.zone == Zone::Battlefield
                        && kinds(*id, o) & 1 != 0
                        && subtypes(*id).has(o.card, subtype)
                        && world.attacking(*id)
                })
                .count() as i128,
            StatValue::OtherNamedCreatures(name) => objects()
                .filter(|(id, o)| {
                    o.controller == owner
                        && o.zone == Zone::Battlefield
                        && kinds(*id, o) & 1 != 0
                        && crate::card_names::same_name(names(*id), name)
                        && (*id != source.card || o.generation != source.generation)
                })
                .count() as i128,
            StatValue::AllAttackingCreatures | StatValue::AllAttackingSubtype(_) => {
                let subtype = match value {
                    StatValue::AllAttackingSubtype(subtype) => Some(subtype),
                    _ => None,
                };
                objects()
                    .filter(|(id, o)| {
                        o.zone == Zone::Battlefield
                            && kinds(*id, o) & 1 != 0
                            && world.attacking(*id)
                            && subtype.is_none_or(|subtype| subtypes(*id).has(o.card, subtype))
                    })
                    .count() as i128
            }
            StatValue::SourceAttackingOrBlocking => i128::from(
                case::is_live(world, source)
                    && (world.attacking(source.card)
                        || (world.object(source.card).controller
                            == self.state.objects[source.card as usize].controller
                            && ability_evaluation::blocking(self, source.card)
                            && kinds(source.card, world.object(source.card)) & CREATURE_KIND != 0)),
            ),
            StatValue::SourceAttacking => i128::from(
                self.state.attack_declared
                    && world.attacking(source.card)
                    && objects().any(|(id, o)| {
                        id == source.card
                            && o.generation == source.generation
                            && o.zone == Zone::Battlefield
                    }),
            ),
            StatValue::SourceNoncreature => i128::from(objects().any(|(id, object)| {
                id == source.card
                    && object.generation == source.generation
                    && object.zone == Zone::Battlefield
                    && kinds(id, object) & 1 == 0
            })),
            StatValue::SourceDashed => {
                let object = world.object(source.card);
                i128::from(
                    world.reference(source.card) == source
                        && object.zone == Zone::Battlefield
                        && object.cast_marker == Some(CastMarker::Dash),
                )
            }
            StatValue::SourceBlitzed => {
                let object = world.object(source.card);
                i128::from(
                    world.reference(source.card) == source
                        && object.zone == Zone::Battlefield
                        && object.cast_marker == Some(CastMarker::Blitz)
                        // A copy acquires a distinct Blitz instance (CR 702.152b),
                        // even if it copied its own original definition.
                        && world.ability_origin(source.card).is_none(),
                )
            }
            StatValue::SourceUntapped => i128::from(objects().any(|(id, object)| {
                id == source.card
                    && object.generation == source.generation
                    && object.zone == Zone::Battlefield
                    && !object.tapped
            })),
            StatValue::CreaturesAttackingYou => objects()
                .filter(|(id, object)| {
                    object.zone == Zone::Battlefield
                        && kinds(*id, object) & 1 != 0
                        && world.attacking_defender(*id) == Some(CombatDefender::Player(owner))
                })
                .count() as i128,
            StatValue::SourceModified
            | StatValue::ControlledModifiedCreatures
            | StatValue::OtherControlledModifiedCreatures
            | StatValue::ControlledAttackingModifiedCreatures => {
                let modified = |id, object: &Object| {
                    Self::object_modified_with(
                        ObjectRef {
                            card: id,
                            generation: object.generation,
                        },
                        has_counters(id),
                        objects(),
                        |id, attachment| {
                            let kind = kinds(id, attachment);
                            (kind & 16 != 0 && subtypes(id).has(attachment.card, "Equipment"))
                                || (kind & 32 != 0
                                    && attachment.controller == object.controller
                                    && subtypes(id).has(attachment.card, "Aura"))
                        },
                    )
                };
                let modified_creature = |id, object: &Object| {
                    object.zone == Zone::Battlefield
                        && kinds(id, object) & 1 != 0
                        && modified(id, object)
                };
                if value == StatValue::SourceModified {
                    i128::from(objects().any(|(id, object)| {
                        id == source.card
                            && object.generation == source.generation
                            && modified_creature(id, object)
                    }))
                } else {
                    objects()
                        .filter(|&(id, object)| {
                            object.controller == owner
                                && (value != StatValue::OtherControlledModifiedCreatures
                                    || id != source.card
                                    || object.generation != source.generation)
                                && (value != StatValue::ControlledAttackingModifiedCreatures
                                    || world.attacking(id))
                                && modified_creature(id, object)
                        })
                        .count() as i128
                }
            }
            StatValue::Tokens(filter) => objects()
                .filter(|&(id, o)| {
                    o.is_token()
                        && Self::count_object_matches(filter, source, owner, id, o, subtypes, kinds)
                })
                .count() as i128,
            StatValue::ControlledCreatureDeparturesThisTurn => i128::from(
                self.state.players[owner.index()].controlled_creature_departures_this_turn,
            ),
            StatValue::DescendedThisTurn => {
                i128::from(self.state.players[owner.index()].descended_this_turn)
            }
            StatValue::PermanentsSacrificedThisTurn => {
                i128::from(world.permanents_sacrificed(owner))
            }
            StatValue::OpponentPoisonCounters => {
                i128::from(self.state.players[owner.other().index()].poison_counters)
            }
            StatValue::SpellsCastThisTurn => {
                i128::from(self.state.players[owner.index()].spells_cast_this_turn)
            }
            StatValue::OpponentSpellsCastThisTurn => {
                i128::from(self.state.players[owner.other().index()].spells_cast_this_turn)
            }
            StatValue::DilemmasFacedThisTurn => {
                i128::from(self.state.players[owner.index()].dilemmas_faced_this_turn)
            }
            StatValue::SurveilledThisTurn => {
                i128::from(self.state.players[owner.index()].surveilled_this_turn)
            }
            StatValue::CommittedCrimeThisTurn => {
                i128::from(self.state.players[owner.index()].committed_crime_this_turn)
            }
            StatValue::SpellsCastAfterFirstThisTurn => i128::from(
                self.state.players[owner.index()]
                    .spells_cast_this_turn
                    .saturating_sub(1),
            ),
            StatValue::CreatureSpellsCastThisTurn => {
                i128::from(self.state.players[owner.index()].creature_spells_cast_this_turn)
            }
            StatValue::InstantSorcerySpellsCastThisTurn => {
                i128::from(self.state.players[owner.index()].instant_sorcery_cast_this_turn)
            }
            StatValue::NoncreatureSpellsCastThisTurn => {
                let player = &self.state.players[owner.index()];
                i128::from(
                    player
                        .spells_cast_this_turn
                        .checked_sub(player.creature_spells_cast_this_turn)
                        .or_rollback("creature spell count cannot exceed total spell count"),
                )
            }
            StatValue::OtherAttackingCreatureCount => objects()
                .filter(|(id, object)| {
                    object.zone == Zone::Battlefield
                        && world.reference(*id) != source
                        && kinds(*id, object) & 1 != 0
                        && world.attacking(*id)
                })
                .count() as i128,
            StatValue::OtherAttackingSubtypeCount(subtype) => {
                let board = matches!(
                    world.layer_owner(),
                    Some(ability_evaluation::LayerOwner::Board(_))
                );
                self.state.attackers.iter().filter(|attacker| {
                    let id = attacker.card;
                    let object = world.object(id);
                    object.zone == Zone::Battlefield
                        && world.reference(id) != source
                        && (board || world.attacking(id))
                        && kinds(id, object) & 1 != 0
                        && subtypes(id).has(world.definition(id), subtype)
                }).count() as i128
            }
            StatValue::CreaturesDiedThisTurn => i128::from(world.creatures_died()),
            StatValue::ControlledNontokenCreaturesDiedThisTurn => {
                i128::from(world.zone_change_turn_history().controlled_nontoken_creature_deaths[owner.index()])
            }
            StatValue::NontokenCreaturesDiedThisTurn => i128::from(world.nontoken_creatures_died()),
            StatValue::LifeGainOccurredThisTurn => i128::from(world.gained_life(owner)),
            StatValue::OpponentNoncombatDamageThisTurn => {
                i128::from(world.damage_turn(owner.other()).received_noncombat)
            }
            StatValue::OpponentNoncombatDamageReceivedThisTurn => {
                i128::try_from(world.damage_turn(owner.other()).received_noncombat_amount)
                    .unwrap_or(i128::MAX)
            }
            StatValue::NoncombatDamageDealtByColorThisTurn(color) => {
                mandatory_loops::reads_damage_total();
                i128::try_from(world.damage_turn(owner).dealt_by_color[color.index()])
                    .capacity("noncombat damage history representation exhausted")
            }
            StatValue::LinkedExileCardTypes => {
                let mut mask = 0u16;
                let origin = world.ability_origin(source.card);
                if let Some(links) = &self.state.linked_choices {
                    for link in links.links.iter().filter(|link| {
                        link.source == source
                            && link.ability_origin == origin
                            && link.acquired_link_cohort.is_none()
                    }) {
                        if let Some((id, object)) = objects().find(|(id, object)| {
                            *id == link.exiled.card
                                && object.generation == link.exiled.generation
                                && object.zone == Zone::Exile
                        }) {
                            mask |= kinds(id, object);
                        }
                    }
                }
                i128::from(mask.count_ones())
            }
            StatValue::LinkedExileManaValue => {
                i128::from(ability_evaluation::linked_exile_mana_value(
                    world, source, world.ability_origin(source.card), None,
                ))
            }
            StatValue::ReturnLinkedExileCardCount => {
                i128::from(ability_evaluation::return_linked_exile_count(world, source))
            }
            StatValue::LinkedExileCardCount => {
                if world.reference(source.card) != source
                    || world.object(source.card).zone != Zone::Battlefield
                {
                    return 0;
                }
                let origin = world.ability_origin(source.card);
                self.state.linked_choices.as_ref().map_or(0, |choices| {
                    choices
                        .links
                        .iter()
                        .filter(|link| {
                            let exiled = world.object(link.exiled.card);
                            link.source == source
                                && link.ability_origin == origin
                                && link.acquired_link_cohort.is_none()
                                && world.reference(link.exiled.card) == link.exiled
                                && exiled.zone == Zone::Exile
                                && exiled.is_card()
                        })
                        .count() as i128
                })
            }
            StatValue::CraftMaterialColorCount => {
                i128::from(self.craft_colors(world, source).count_ones())
            }
            StatValue::CraftMaterialPower => craft_power(),
            StatValue::LifeLostThisTurn => i128::from(world.lost_life(owner)),
            StatValue::GrossLifeLostThisTurn => i128::try_from(world.life_lost_amount(owner))
                .capacity("life loss count representation exhausted"),
            StatValue::LifeGainedThisTurn => i128::try_from(world.life_gained_amount(owner))
                .capacity("life gain count representation exhausted"),
            StatValue::ControllerLife => world.life(owner),
            StatValue::ControllerHalfLifeRoundedUp => {
                let life = world.life(owner).max(0);
                life / 2 + life % 2
            }
            StatValue::ControllerHasMostLife => {
                i128::from(world.life(owner) >= world.life(owner.other()))
            }
            StatValue::HighestLifeTotal => world.life(Player::P0).max(world.life(Player::P1)),
            StatValue::PlacedPlusOneOnCreatureThisTurn => i128::from(
                world
                    .counter_placements_this_turn()
                    .as_ref()
                    .is_some_and(|rows| {
                        rows.iter()
                            .any(|row| row.placed_by == owner && row.plus_one_on_creature)
                    }),
            ),
            StatValue::DungeonsCompleted(dungeon) => {
                world.game().dungeons_completed(owner, dungeon)
            }
            StatValue::DistinctDungeonsCompleted => world.game().distinct_dungeons_completed(owner),
            StatValue::IsDayNight(designation) => {
                i128::from(world.day_night() == Some(designation))
            }
            StatValue::ControllerSpeed => i128::from(self.state.players[owner.index()].speed),
            StatValue::NonbasicLands(relation) => {
                nonbasic_lands_in_world(world, owner, relation) as i128
            }
            StatValue::OpponentControlsMoreLands => {
                let counts = land_counts_in_world(world);
                i128::from(counts[owner.other().index()] > counts[owner.index()])
            }
            StatValue::OpponentLifeAtMost(maximum) => {
                i128::from(world.life(owner.other()) <= i128::from(maximum))
            }
            StatValue::ControllerLifeAboveStarting { minimum } => {
                i128::from(world.life(owner) >= STARTING_LIFE + i128::from(minimum))
            }
            StatValue::ControllerLifeAtMostHalfStarting => {
                i128::from(world.life(owner) <= STARTING_LIFE / 2)
            }
            StatValue::ControllerLifeBelowStarting => {
                STARTING_LIFE.saturating_sub(world.life(owner)).max(0)
            }
            StatValue::CountWithColors { filter, mask } => objects()
                .filter(|&(id, o)| {
                    Self::count_object_matches(filter, source, owner, id, o, subtypes, kinds)
                        && colors(id) & mask != 0
                })
                .count() as i128,
            StatValue::HasColor { filter, color } => i128::from(objects().any(|(id, o)| {
                Self::count_object_matches(filter, source, owner, id, o, subtypes, kinds)
                    && colors(id) & (1u8 << color.index()) != 0
            })),
            StatValue::CardTypes(filter) if filter == CountFilter::in_your_graveyard(0) => {
                i128::from(world.graveyard_card_type_masks()[owner.index()].count_ones())
            }
            StatValue::Colors(filter) | StatValue::CardTypes(filter) => {
                if matches!(value, StatValue::CardTypes(_)) && filter.zone == CountZone::Graveyard {
                    record_graveyard_card_type_walk(self.state.objects.len());
                }
                objects()
                    .filter(|&(id, o)| {
                        Self::count_object_matches(filter, source, owner, id, o, subtypes, kinds)
                    })
                    .fold(0u16, |mask, (id, object)| {
                        mask | if matches!(value, StatValue::Colors(_)) {
                            u16::from(colors(id))
                        } else {
                            kinds(id, object)
                        }
                    })
                    .count_ones() as i128
            },
            StatValue::GraveyardCopiesForSpell(name) => objects()
                .filter(|&(id, object)| {
                    object.zone==Zone::Graveyard && object.is_card()
                        && (crate::card_names::same_name(names(id),name) ||
                            (world.definition(id).static_fragments()
                                .any(|fragment| matches!(fragment,crate::cards::StaticAbilityFragment::GraveyardCountsAsForSpell(spell) if crate::card_names::same_name(spell,name)))
                                && world.printed_abilities_available(id)))
                }).count() as i128,
            StatValue::NamedCount { filter, name } => {
                let count = || {
                    objects()
                        .filter(|&(id, o)| {
                            Self::count_object_matches(
                                filter, source, owner, id, o, subtypes, kinds,
                            ) && crate::card_names::same_name(names(id), name)
                        })
                        .count()
                };
                let count = if filter.zone == CountZone::Battlefield && !filter.other {
                    ability_evaluation::filtered_count(world, filter, owner, Some(name), count)
                } else {
                    count()
                };
                count as i128
            }
            StatValue::CountAllKinds(filter) => i128::try_from(
                objects()
                    .filter(|&(id, o)| {
                        Self::count_object_matches(filter, source, owner, id, o, subtypes, kinds)
                            && kinds(id, o) & filter.kind == filter.kind
                    })
                    .count(),
            )
            .capacity("stat count exhausted"),
            StatValue::Count(filter) => self.count_filter_in_world(world, filter, source, owner),
            StatValue::OwnTurnCountAtLeast { filter, minimum } => {
                if self.state.active != owner {
                    return 0;
                }
                let count = self.count_filter_in_world(world, filter, source, owner);
                if count >= i128::from(minimum) { count } else { 0 }
            }
            StatValue::LargestControlledCreatureTypeGroup => {
                let mut counts = [0usize; crate::cards::CREATURE_TYPES.len()];
                for (id, object) in objects().filter(|&(id, object)| {
                    object.zone == Zone::Battlefield
                        && object.controller == owner
                        && kinds(id, object) & 1 != 0
                }) {
                    for index in subtypes(id).creature_type_set(object.card).indices() {
                        counts[index] += 1;
                    }
                }
                counts.into_iter().max().unwrap_or(0) as i128
            }
            StatValue::DistinctControlledCreatureTypesExcept(excluded) => {
                let mut seen = [false; crate::cards::CREATURE_TYPES.len()];
                for (id, object) in objects().filter(|&(id, object)| {
                    object.zone == Zone::Battlefield
                        && object.controller == owner
                        && kinds(id, object) & 1 != 0
                        && !subtypes(id).has(object.card, excluded)
                }) {
                    for index in subtypes(id).creature_type_set(object.card).indices() {
                        seen[index] = true;
                    }
                }
                seen.into_iter().filter(|present| *present).count() as i128
            }
            StatValue::CreaturesOfChosenType => {
                let Some(EntryChoiceValue::CreatureType(typ)) = world.entry_value(source) else {
                    return 0;
                };
                objects()
                    .filter(|&(id, object)| {
                        object.zone == Zone::Battlefield
                            && object.controller == owner
                            && kinds(id, object) & 1 != 0
                            && subtypes(id).has(object.card, typ.name())
                    })
                    .count() as i128
            }
            StatValue::DistinctOwnGraveyardNonlandManaCosts => {
                // The catalogue bounds both the set of distinct costs and the
                // number of symbols in each cost, independently of board size.
                let costs: std::collections::BTreeSet<_> = objects()
                    .filter(|&(id, object)| {
                        object.owner == owner
                            && object.zone == Zone::Graveyard
                            && object.is_card()
                            && kinds(id, object) & 2 == 0
                    })
                    .filter_map(|(_, object)| {
                        let cost = object.card.front_face().info().mana_cost;
                        if cost.is_empty() {
                            return None;
                        }
                        // Split cards combine their generic totals. Other symbols
                        // stay separate, including hybrid and Phyrexian symbols.
                        let mut generic = 0u64;
                        let mut symbols = std::collections::BTreeMap::new();
                        for (symbol, _) in cost.split('{').skip(1).filter_map(|s| s.split_once('}'))
                        {
                            if let Ok(amount) = symbol.parse::<u32>() {
                                generic += u64::from(amount);
                            } else {
                                *symbols.entry(symbol).or_insert(0u32) += 1;
                            }
                        }
                        Some((generic, symbols))
                    })
                    .collect();
                costs.len() as i128
            }
            StatValue::DistinctManaValues(filter)
            | StatValue::DistinctManaValuesWithCounter { filter, .. } => {
                let counter = match value {
                    StatValue::DistinctManaValuesWithCounter { counter, .. } => Some(counter),
                    _ => None,
                };
                let mut values: Vec<_> = objects()
                    .filter(|&(id, o)| {
                        Self::count_object_matches(filter, source, owner, id, o, subtypes, kinds)
                            && counter.is_none_or(|kind| counter_count(id, kind) > 0)
                    })
                    .map(|(id, _)| mana_value(id))
                    .collect();
                linear::order(&mut values, |&v| u128::from(v));
                values.dedup();
                values.len() as i128
            }
            StatValue::DistinctBasicOrTypedLandNames(types) => {
                // Keys are immutable catalogue names. The tree depth depends on
                // that fixed vocabulary, independently of the number of objects.
                let names: std::collections::BTreeSet<_> = objects()
                    .filter(|&(id, land)| {
                        land.zone == Zone::Battlefield
                            && land.controller == owner
                            && kinds(id, land) & 2 != 0
                            && (land.card.is_basic_land()
                                || types.iter().any(|kind| subtypes(id).has(land.card, words.subtype(kind))))
                    })
                    .map(|(id, _)| crate::card_names::comparison_key(names(id)))
                    .filter(|name| !name.is_empty())
                    .collect();
                names.len() as i128
            }
            StatValue::DistinctNames(filter) => {
                legality_work::relation_reads(self.state.objects.len());
                let names: std::collections::BTreeSet<_> = objects()
                    .filter(|&(id, o)| {
                        Self::count_object_matches(filter, source, owner, id, o, subtypes, kinds)
                    })
                    .map(|(id, _)| crate::card_names::comparison_key(names(id)))
                    .filter(|name| !name.is_empty())
                    .collect();
                names.len() as i128
            }
            StatValue::DistinctControlledCreatureTokenNames => {
                let names: std::collections::BTreeSet<_> = objects()
                    .filter(|&(id, object)| {
                        object.zone == Zone::Battlefield
                            && object.controller == owner
                            && world.is_token(id)
                            && kinds(id, object) & 1 != 0
                    })
                    .map(|(id, _)| crate::card_names::comparison_key(names(id)))
                    .filter(|name| !name.is_empty())
                    .collect();
                names.len() as i128
            }
            StatValue::OwnedGraveyardOrFaceUpExileNameOrSubtype { name, subtype } => objects()
                .filter(|&(id, object)| {
                    object.owner == owner
                        && object.is_card()
                        && (object.zone == Zone::Graveyard
                            || object.zone == Zone::Exile
                                && !self.exiled_face_down(world.reference(id)))
                        && (names(id) == name || subtypes(id).has(object.card, subtype))
                })
                .count()
                as i128,
            StatValue::CountUnion([first, second]) if first.zone != second.zone => {
                self.count_filter_in_world(world, words.count_filter(*first), source, owner)
                    + self.count_filter_in_world(world, words.count_filter(*second), source, owner)
            }
            StatValue::CountUnion(filters) | StatValue::CardTypesUnion(filters) => {
                let matching = objects().filter(|&(id, o)| {
                    filters.iter().any(|&filter| {
                        Self::count_object_matches(words.count_filter(filter), source, owner, id, o, subtypes, kinds)
                    })
                });
                if matches!(value, StatValue::CardTypesUnion(_)) {
                    matching
                        .fold(0u16, |mask, (id, o)| mask | kinds(id, o))
                        .count_ones() as i128
                } else {
                    matching.count() as i128
                }
            }
            StatValue::GreatestManaValue(filter) => i128::from(
                objects()
                    .filter(|&(id, o)| {
                        Self::count_object_matches(filter, source, owner, id, o, subtypes, kinds)
                    })
                    .map(|(id, _)| mana_value(id))
                    .max()
                    .unwrap_or(0),
            ),
            StatValue::TotalManaValue(CONTROLLED_NONCREATURE_ARTIFACTS) => {
                self.noncreature_artifact_mana_value(world, owner)
            }
            StatValue::TotalManaValue(filter) => {
                record_total_mana_value_walk(self.state.objects.len());
                objects()
                    .filter(|&(id, o)| {
                        Self::count_object_matches(filter, source, owner, id, o, subtypes, kinds)
                    })
                    .try_fold(0i128, |total, (id, _)| {
                        total.checked_add(i128::from(mana_value(id)))
                    })
                    .capacity("total mana value exhausted")
            }
            StatValue::GraveyardPermanentTypes => objects()
                .filter(|(_, o)| o.zone == Zone::Graveyard && o.owner == owner && o.is_card())
                .fold(0u16, |mask, (id, o)| {
                    mask | (kinds(id, o) & crate::cards::PERMANENT_KINDS)
                })
                .count_ones() as i128,
            StatValue::GraveyardCardTypes => {
                let [first, second] = world.graveyard_card_type_masks();
                i128::from((first | second).count_ones())
            }
            StatValue::Parity { .. }
            | StatValue::Not(_)
            | StatValue::AtLeast { .. }
            | StatValue::Exactly { .. }
            | StatValue::GroupsOf { .. }
            | StatValue::Sum(_) => unreachable!(),
        }
        })
    }
    pub(super) fn nonbasic_land_count(&self, controller: Player) -> usize {
        nonbasic_lands_in_world(self, controller, CastRelation::You)
    }

    pub(super) fn amount_value(
        &self,
        value: AmountValue,
        source: ObjectRef,
        owner: Player,
    ) -> u128 {
        linear::amount(value, |value| match value {
            AmountValue::Fixed(n) | AmountValue::MadnessXOr(n) => u128::from(n),
            AmountValue::SourceMutations => u128::from(self.mutation_count(source)),
            AmountValue::CrewContributorCount => self.crew_contributors(source).len() as u128,
            AmountValue::SourceDamageReceivedThisTurn => {
                mandatory_loops::reads_damage_total();
                self.damage_received_this_turn(source)
            }
            AmountValue::SourceDamageDealtThisTurn => {
                mandatory_loops::reads_damage_total();
                self.damage_dealt_this_turn(source)
            }
            AmountValue::CraftMaterialManaValue => self
                .crafted_exiled_cards(source)
                .into_iter()
                .map(|object| u128::from(self.object_mana_value(object.card)))
                .sum(),
            AmountValue::OtherControlledPermanentsManaValueAtLeast(minimum) => {
                self.state
                    .objects
                    .iter()
                    .enumerate()
                    .filter(|&(index, object)| {
                        let id = index as CardId;
                        self.on_battlefield(id)
                            && object.controller == owner
                            && self.object_ref(id) != source
                            && self.object_mana_value(id) >= minimum
                    })
                    .count() as u128
            }
            AmountValue::DistinctControlledCreatureKeywordFamilies(families) => {
                let query = self.characteristic_query();
                let mut combined = Keywords::NONE;
                for (index, object) in self.state.objects.iter().enumerate() {
                    let id = index as CardId;
                    if self.on_battlefield(id)
                        && object.controller == owner
                        && ability_world::CharacteristicWorld::kinds(&query, id) & 1 != 0
                    {
                        combined = combined.union(query.keywords(id));
                    }
                }
                families
                    .iter()
                    .filter(|&&family| combined.intersects(family))
                    .count() as u128
            }
            AmountValue::EquippedCreaturesYouControl => self.equipped_creature_count(owner),
            AmountValue::TokensYouControl => self.controlled_token_ids(owner).count() as u128,
            AmountValue::NonbasicLandsYouControl => self.nonbasic_land_count(owner) as u128,
            AmountValue::GreatestPermanentPower { filter, minimum } => {
                let query = self.characteristic_query();
                (0..self.state.objects.len())
                    .map(|id| id as CardId)
                    .filter(|&id| {
                        battlefield_groups::filter_matches_in_world(&query, filter, owner, id)
                    })
                    .map(|id| query.stats(id).power)
                    .fold(i128::from(minimum), i128::max) as u128
            }
            AmountValue::GreatestCreaturePower(filter)
            | AmountValue::GreatestCreaturePowerWithoutSubtype { filter, .. }
            | AmountValue::GreatestFilteredCreatureToughness(filter)
            | AmountValue::GreatestCreaturePowerOrToughness(filter) => {
                let query = self.characteristic_query();
                (0..self.state.objects.len())
                    .map(|id| id as CardId)
                    .filter(|&id| query.creature_matches(filter, owner, source, id))
                    .filter(|&id| match value {
                        AmountValue::GreatestCreaturePowerWithoutSubtype { subtype, .. } => {
                            !query.subtypes(id).has(query.definition(id), subtype)
                        }
                        _ => true,
                    })
                    .map(|id| {
                        let stats = query.stats(id);
                        match value {
                            AmountValue::GreatestFilteredCreatureToughness(_) => stats.toughness,
                            AmountValue::GreatestCreaturePowerOrToughness(_) => {
                                stats.power.max(stats.toughness)
                            }
                            _ => stats.power,
                        }
                    })
                    .max()
                    .unwrap_or(0)
                    .max(0) as u128
            }
            AmountValue::GreatestCreatureCardPowerInGraveyard => {
                let query = self.characteristic_query();
                self.state
                    .objects
                    .iter()
                    .enumerate()
                    .filter(|(_, object)| {
                        object.owner == owner
                            && object.zone == Zone::Graveyard
                            && object.is_card()
                            && object.card.is_creature()
                    })
                    .map(|(id, _)| query.stats(id as CardId).power)
                    .max()
                    .unwrap_or(0)
                    .max(0) as u128
            }
            AmountValue::GreatestCreatureToughness => {
                self.greatest_creature_toughness(owner).max(0) as u128
            }
            AmountValue::OpponentCreaturesExiledThisTurn => u128::from(
                self.state.players[owner.other().index()].controlled_creatures_exiled_this_turn,
            ),
            AmountValue::ControllerCyclingCardsInGraveyard => {
                self.cycling_cards_in_graveyard(owner)
            }
            AmountValue::ControllerLibrarySize => self.library_card_count(owner) as u128,
            AmountValue::ControllerHandDeficit(n) => {
                u128::from(n).saturating_sub(self.hand_count(owner) as u128)
            }
            AmountValue::OpponentHandSizeExcess => {
                self.hand_count(owner.other())
                    .saturating_sub(self.hand_count(owner)) as u128
            }
            AmountValue::SourceTotalCounters => self
                .stat_value(StatValue::SourceTotalCounters, source, owner)
                .max(0) as u128,
            AmountValue::SourceCounterQuantity(kind) => {
                u128::from(self.source_counter_quantity_live(source, kind).unwrap_or(0))
            }
            AmountValue::PaidSourceCounterQuantity(_)
            | AmountValue::Opponents
            | AmountValue::TargetPlayerHandSize
            | AmountValue::TargetPlayerStat { .. }
            | AmountValue::TargetPlayerCounterDeficit { .. }
            | AmountValue::TargetPermanentStat { .. }
            | AmountValue::CountExceptSubject { .. }
            | AmountValue::TargetPermanentManaValue(_)
            | AmountValue::TargetCardManaValue(_)
            | AmountValue::TargetSpellManaValue(_)
            | AmountValue::TargetCardsTotalManaValue(_)
            | AmountValue::TargetDamagedThisTurn(_)
            | AmountValue::TargetNoncombatDamagedThisTurn(_)
            | AmountValue::TargetPlayerLibraryToGraveyardThisTurn
            | AmountValue::EnchantedPlayerGraveyardArrivalsThisTurn
            | AmountValue::ControllerLandSurplusOverTarget
            | AmountValue::TargetPlayerCreatureCount
            | AmountValue::TargetPlayerGreatestCreaturePower
            | AmountValue::TargetPlayersCreatureCount
            | AmountValue::DelayedExiledCardCount
            | AmountValue::MilledCreatures
            | AmountValue::MilledGraveyardCardKinds(_)
            | AmountValue::MilledCardKinds { .. }
            | AmountValue::MilledSubtypeCount(_)
            | AmountValue::MilledCardsOfColor(_)
            | AmountValue::MovedCount
            | AmountValue::LinkedExileCardsOfKinds(_)
            | AmountValue::MovedCountShortfall(_)
            | AmountValue::CapturedEntryResultCount
            | AmountValue::RememberedControllerCount
            | AmountValue::RememberedExileManaValue
            | AmountValue::PaidAdditionalCostCount
            | AmountValue::PaidCreatureSacrificeCount
            | AmountValue::PaidDiscardManaValue
            | AmountValue::PaidPlayerCounters
            | AmountValue::PaidAdditionalCostSelectionCount
            | AmountValue::ChosenX
            | AmountValue::ChosenXWithThresholdMultiplier { .. }
            | AmountValue::KickerCount
            | AmountValue::ResolutionManaPaid
            | AmountValue::ReflexiveSubjectCount
            | AmountValue::EventObjectCount
            | AmountValue::ReflexiveTargetLimit
            | AmountValue::ManaSpentOfColor(_)
            | AmountValue::ManaSpent
            | AmountValue::ModifiedCreaturesAtCast
            | AmountValue::CastCardTypeCount
            | AmountValue::CastSpellManaValue
            | AmountValue::CastOrCopySpellManaValue
            | AmountValue::OtherSpellsCastThisTurn
            | AmountValue::NoncreatureSpellsCastByCastingPlayer
            | AmountValue::CaveManaSpent
            | AmountValue::TreasureManaSpent
            | AmountValue::SnowManaSpent
            | AmountValue::ConvokingCreatures
            | AmountValue::DiscoverEventAmount
            | AmountValue::DiscoverManaValueShortfall
            | AmountValue::CastSpellManaSymbols(_)
            | AmountValue::SpellColors
            | AmountValue::ColorsSpent
            | AmountValue::SacrificedPower
            | AmountValue::SacrificeCostPower
            | AmountValue::SacrificeCostManaValueWithBonus(_)
            | AmountValue::ExiledCostManaValue
            | AmountValue::ResolutionSacrificedManaValue
            | AmountValue::TappedCostCreaturePower
            | AmountValue::ChosenCostCreaturePower
            | AmountValue::TargetCreaturePower
            | AmountValue::EnteringCreaturePower
            | AmountValue::EnteringCreatureToughness
            | AmountValue::RevealedCreaturePower
            | AmountValue::RevealedCreatureToughness
            | AmountValue::SacrificedToughness
            | AmountValue::SourcePower
            | AmountValue::SourceToughness
            | AmountValue::SourceEquipmentCount
            | AmountValue::SourceAuraOrEquipmentCount
            | AmountValue::DeclaredAttackerCount
            | AmountValue::EventObjectTotalCounters
            | AmountValue::OtherZombieEntriesThisTurn
            | AmountValue::SubtypeEntriesThisTurn(_)
            | AmountValue::LifeEventAmount
            | AmountValue::DiscardEventAmount
            | AmountValue::DiscardedCardManaValue
            | AmountValue::DamageEventAmount
            | AmountValue::DepartureManaValue
            | AmountValue::EnteringPower
            | AmountValue::ExcessDamage
            | AmountValue::ExcessDamageEventAmount
            | AmountValue::DamageDealtThisWay
            | AmountValue::CountersRemovedByPrevention
            | AmountValue::PreventedDamageAmount
            | AmountValue::UntapStepCount
            | AmountValue::CounterPlacementAmount
            | AmountValue::CounterRemovalAmount
            | AmountValue::ResolutionRemovedCounters
            | AmountValue::PlusOneCountersPutOnControlledCreaturesThisTurn
            | AmountValue::ManaAbilityOutput
            | AmountValue::DepartureCounterCount(_)
            | AmountValue::DeathEventControlledAuras
            | AmountValue::DeathEventPower
            | AmountValue::DeathPowerAboveSource
            | AmountValue::SacrificeEventManaValue
            | AmountValue::DeathEventCounterTotal
            | AmountValue::DeathEventToughness
            | AmountValue::DamageReceivedAmount
            | AmountValue::DamagedPlayerStat(_)
            | AmountValue::EventPlayerStat(_) => 0, // Off-stack expressions have no event packet.
            AmountValue::Stat(value) => self.stat_value(value, source, owner).max(0) as u128,
            AmountValue::LifeGainedThisTurn => {
                self.state.players[owner.index()].life_gained_this_turn
            }
            AmountValue::LifeLostThisTurn => self.state.players[owner.index()].life_lost_this_turn,
            AmountValue::OpponentLifeLostThisTurn => {
                self.state.players[owner.other().index()].life_lost_this_turn
            }
            AmountValue::OpponentLifeLossShortfall(threshold) => u128::from(threshold)
                .saturating_sub(self.state.players[owner.other().index()].life_lost_this_turn),
            AmountValue::Divided { .. }
            | AmountValue::Reduced { .. }
            | AmountValue::Multiple { .. }
            | AmountValue::Sum(_) => {
                unreachable!()
            }
        })
    }
}
