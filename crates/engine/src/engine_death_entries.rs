//! Replacement tokens enter in the event which removed their providers.
//! Freeze the active rules (including survivors) before the first departure.
//! Keep no prior Game or hidden objects in a pending replacement choice.
use super::*;
use crate::cards::{ReplacementSpec, StaticAbilityFragment as Fragment};

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
struct Provider {
    source: ObjectRef,
    player: Player,
    definition: Card,
    slot: usize,
    amount: u64,
    chosen: Option<&'static str>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub(super) struct Sources {
    providers: legality_work::Rows<Provider>,
    suppressed: bool,
    artifact: [bool; 2],
    creature_food: bool,
    creatures: [(bool, subtypes::CreatureTypeSet); 2],
    pub(super) counters: legality_work::Rows<(Player, ReplacementEffectView)>,
    prohibited: u16,
    blocked: legality_work::Rows<(Player, u16, CounterKind)>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Default)]
pub(super) struct Effects {
    pub(super) taps: Vec<EntryTapEffect>,
    pub(super) attacking: bool,
    pub(super) tapped: bool,
    pub(super) riot: Option<riot::Preparation>,
    pub(super) bonuses: std::collections::BTreeMap<CounterKind, u64>,
}

impl Sources {
    pub(super) fn bytes(&self) -> usize {
        self.providers.len() * std::mem::size_of::<Provider>()
            + self.counters.len() * std::mem::size_of::<(Player, ReplacementEffectView)>()
            + self.blocked.len() * std::mem::size_of::<(Player, u16, CounterKind)>()
    }
    pub(super) fn has_counter_replacements(&self) -> bool {
        !self.counters.is_empty() || self.kind_sensitive()
    }
    pub(super) fn kind_sensitive(&self) -> bool {
        self.prohibited != 0 || !self.blocked.is_empty()
    }
    pub(super) fn is_empty(&self) -> bool {
        !self.suppressed && self.providers.is_empty() && !self.has_counter_replacements()
    }

    // Layer-four grants precede ability loss. Merge only membership and card
    // type bits, so a surviving provider can never add a second instance.
    pub(super) fn apply_types(
        &self,
        controller: Player,
        kinds: &mut u16,
        types: &mut GrantedSubtypes,
    ) {
        if self.artifact[controller.index()] && crate::cards::nonland_permanent(*kinds) {
            *kinds |= crate::cards::ARTIFACT_KIND;
        }
        if *kinds & crate::cards::CREATURE_KIND != 0 {
            if self.creature_food {
                *kinds |= crate::cards::ARTIFACT_KIND;
                types.include_food();
            }
            types.include_creature_grants(self.creatures[controller.index()]);
        }
    }
    pub(super) fn remove_prohibited(&self, kinds: u16, controller: Player, amount: &mut Counters) {
        if self.prohibited & kinds != 0 {
            *amount = Counters::default();
            return;
        }
        for &(player, mask, kind) in &self.blocked {
            if player == controller && mask & kinds != 0 {
                amount.set(kind, 0);
            }
        }
    }
    pub(super) fn freeze(game: &Game) -> Self {
        use Fragment::*;
        use ability_world::CharacteristicWorld;
        let query = game.characteristic_query();
        let mut result = Self {
            // A fresh token cannot be the source of an "other creatures" effect.
            creature_food: characteristic_layers::other_creatures_food_timestamp(game, CardId::MAX)
                .is_some(),
            ..Self::default()
        };
        for p in [Player::P0, Player::P1] {
            result.artifact[p.index()] = characteristic_layers::add_nonland_permanent_artifact(
                game,
                p,
                crate::cards::CREATURE_KIND,
            ) & crate::cards::ARTIFACT_KIND
                != 0;
            result.creatures[p.index()] = subtypes::collect_cross_zone_creature_subtypes(game, p);
        }
        let mut counts = std::collections::BTreeMap::new();
        let mut attacking = [None; 2];
        for &id in legality_work::rows(&game.state.static_sources) {
            let object = &game.state.objects[id as usize];
            if object.zone != Zone::Battlefield {
                continue;
            }
            let source = game.object_ref(id);
            let controller = object.controller;
            for (slot, fragment) in object.card.static_fragments().enumerate() {
                let mut provider = Provider {
                    source,
                    player: controller,
                    definition: object.card,
                    slot,
                    amount: 1,
                    chosen: None,
                };
                let mut active = || {
                    let available =
                        query.continuous_fragment_available(id, |f| std::ptr::eq(f, fragment));
                    // If an Aura also leaves, its former recipient might regain
                    // the ability. An empty pre-event set is still authoritative.
                    result.suppressed |= !available;
                    available
                };
                match *fragment {
                    CounterProhibition(mask) if active() => result.prohibited |= mask,
                    PermanentCounterKindProhibition {
                        kinds,
                        kind,
                        relation,
                    } if active() => {
                        for player in [Player::P0, Player::P1] {
                            if relation.matches(controller, player) {
                                result.blocked.push((player, kinds, kind))
                            }
                        }
                    }
                    Replacement(ability, spec)
                        if spec.replaces_permanent_counters()
                            && !matches!(spec, ReplacementSpec::SelfCounters { .. })
                            && active() =>
                    {
                        if let ReplacementSpec::DoubleCountersPlacedByController { condition } =
                            spec
                            && game.value(condition, id) == 0
                        {
                            continue;
                        }
                        result.counters.push((
                            controller,
                            ReplacementEffectView {
                                source,
                                source_card: object.card,
                                ability,
                            },
                        ));
                    }
                    OpponentEntryTapped(_)
                    | ControlledEntryUntapped(_)
                    | GrantRiotToOtherControlledSubtype(_)
                    | NonbasicLandsEnterTapped
                    | OpponentNonbasicLandsEnterTapped
                    | OpponentSnowLandsEnterTapped
                    | CreaturesEnterTappedExceptSubtype(_)
                    | ControlledLegendaryCreatureEntryCounter(_)
                    | ControlledCreatureSubtypeEntryCounters { .. }
                    | ControlledSubtypeEntryCounters { .. }
                    | ControlledAdventureCreatureEntryCounter
                    | OtherControlledNonHumanEntryCounter
                    | ControlledPlaneswalkerEntryLoyalty
                    | OtherControlledEntryCountersByManaValue { .. }
                        if active() =>
                    {
                        result.providers.push(provider)
                    }
                    EnchantedPlayerCreaturesEnterTapped if active() => {
                        if let Some(player) = object.attached_to_player {
                            provider.player = player;
                            result.providers.push(provider);
                        }
                    }
                    ControlledCreatureEntryTappedAttacking if active() => {
                        if *attacking[controller.index()].get_or_insert_with(|| {
                            !entry_tap::controlled_creature_attacking_entry_sources(
                                game, controller, 1,
                            )
                            .is_empty()
                        }) {
                            result.providers.push(provider)
                        }
                    }
                    OtherSubtypeEntryCountersAfterOpponentLifeLoss { .. }
                        if game.state.players[controller.other().index()].life_lost_this_turn
                            > 0
                            && active() =>
                    {
                        result.providers.push(provider)
                    }
                    OtherControlledChosenCreatureEntryCounter if active() => {
                        if let Some(EntryChoiceValue::CreatureType(chosen)) =
                            game.entry_value(source)
                        {
                            provider.chosen = Some(chosen.name());
                            result.providers.push(provider);
                        }
                    }
                    OtherControlledCreatureEntryCountersByStat { amount, .. } if active() => {
                        provider.amount =
                            u64::try_from(game.stat_value(amount, source, controller).max(0))
                                .capacity("entry counter bonus exhausted");
                        result.providers.push(provider);
                    }
                    ControlledCreatureEntryCountersForLandsEntered if active() => {
                        provider.amount =
                            game.state.players[controller.index()].lands_entered_this_turn;
                        result.providers.push(provider);
                    }
                    OtherSubtypeEntryCounters(subtype) if active() => {
                        provider.amount = *counts
                            .entry((controller.index(), subtype))
                            .or_insert_with(|| {
                                let count = game
                                    .state
                                    .objects
                                    .iter()
                                    .enumerate()
                                    .filter(|(other, o)| {
                                        o.zone == Zone::Battlefield
                                            && o.controller == controller
                                            && game
                                                .granted_subtypes(*other as CardId)
                                                .has(o.card, subtype)
                                    })
                                    .count();
                                u64::try_from(count).capacity("entry counter count exhausted")
                            });
                        result.providers.push(provider);
                    }
                    _ => {}
                }
            }
        }
        result
    }

    // A repeated token group shares one prospective view. Source identity stays
    // exact when the affected player has to order tap and untap effects.
    fn effects(&self, game: &Game, movement: &entries::EntryMove) -> Effects {
        use Fragment::*;
        let mut result = Effects::default();
        if self.providers.is_empty() {
            result.taps.extend(entry_tap::turn_land_tap_effects(
                game,
                movement.controller,
                movement.entry_kinds(),
            ));
            return result;
        }
        let mut view = game
            .ghost_entry_preview(&movement.replacement_preview())
            .unwrap_or_else(|| movement.before.clone());
        let controller = movement.controller;
        self.apply_types(controller, &mut view.kinds, &mut view.granted_subtypes);
        let mut riot = 0usize;
        let mut untaps = Vec::new();
        let mut taps = Vec::new();
        let mut tapped_by = linear::IdSet::default();
        for provider in &self.providers {
            let same = provider.player == controller;
            let creature = view.is_creature();
            let land = view.kinds & 2 != 0;
            let mut add = |kind: CounterKind, n: u64| {
                let current = result.bonuses.entry(kind).or_default();
                *current = current
                    .checked_add(n)
                    .capacity("entry counter bonus exhausted");
            };
            let tap = EntryTapEffect {
                source: provider.source,
                intrinsic: false,
                kind: EntryTapKind::Tapped,
            };
            let fragment = provider
                .definition
                .static_fragments()
                .nth(provider.slot)
                .or_rollback("frozen entry provider");
            match *fragment {
                ControlledCreatureEntryTappedAttacking
                    if same && creature && view.kinds & crate::cards::BATTLE_KIND == 0 =>
                {
                    result.attacking = true;
                    result.taps.push(tap);
                }
                ControlledEntryUntapped(mask) if same && view.kinds & mask != 0 => {
                    untaps.push(EntryTapEffect {
                        kind: EntryTapKind::Untapped,
                        ..tap
                    })
                }
                OpponentEntryTapped(mask) if !same && view.kinds & mask != 0 => taps.push(tap),
                CreaturesEnterTappedExceptSubtype(name) if creature && !view.has_subtype(name) => {
                    taps.push(tap)
                }
                EnchantedPlayerCreaturesEnterTapped if same && creature => taps.push(tap),
                NonbasicLandsEnterTapped if land && !view.card.is_basic_land() => taps.push(tap),
                OpponentNonbasicLandsEnterTapped if !same && land && !view.card.is_basic_land() => {
                    taps.push(tap)
                }
                OpponentSnowLandsEnterTapped if !same && land && view.snow => taps.push(tap),
                _ if !same => {}
                GrantRiotToOtherControlledSubtype(name) if view.has_subtype(name) => {
                    riot += 1;
                }
                ControlledLegendaryCreatureEntryCounter(kind)
                    if creature && view.is_legendary() =>
                {
                    add(kind, 1)
                }
                ControlledCreatureSubtypeEntryCounters {
                    subtypes,
                    kind,
                    amount,
                } if creature && subtypes.iter().any(|name| view.has_subtype(name)) => {
                    add(kind, amount)
                }
                ControlledSubtypeEntryCounters {
                    subtype,
                    kind,
                    amount,
                }
                | OtherSubtypeEntryCountersAfterOpponentLifeLoss {
                    subtype,
                    kind,
                    amount,
                } if view.has_subtype(subtype) => add(kind, amount),
                ControlledAdventureCreatureEntryCounter
                    if creature && view.card.adventure_spell().is_some() =>
                {
                    add(CounterKind::PlusOne, 1)
                }
                OtherControlledNonHumanEntryCounter if creature && !view.has_subtype("Human") => {
                    add(CounterKind::PlusOne, 1)
                }
                ControlledPlaneswalkerEntryLoyalty
                    if view.kinds & crate::cards::PLANESWALKER_KIND != 0 =>
                {
                    add(CounterKind::Loyalty, 1)
                }
                OtherControlledEntryCountersByManaValue {
                    filter,
                    kind,
                    maximum,
                    at_most,
                    above,
                } if replacements::matches_filter_values(
                    filter,
                    view.kinds,
                    view.granted_subtypes,
                    view.card,
                    view.power,
                    view.battle_protector,
                    controller,
                ) =>
                {
                    add(
                        kind,
                        u64::from(if view.source_mana_value <= maximum {
                            at_most
                        } else {
                            above
                        }),
                    )
                }
                OtherControlledChosenCreatureEntryCounter
                    if creature && provider.chosen.is_some_and(|name| view.has_subtype(name)) =>
                {
                    add(CounterKind::PlusOne, 1)
                }
                OtherControlledCreatureEntryCountersByStat { kind, .. } if creature => {
                    add(kind, provider.amount)
                }
                ControlledCreatureEntryCountersForLandsEntered if creature => {
                    add(CounterKind::PlusOne, provider.amount)
                }
                OtherSubtypeEntryCounters(name) if view.has_subtype(name) => {
                    add(CounterKind::PlusOne, provider.amount)
                }
                _ => {}
            }
        }
        if riot != 0 {
            let mut counter = Counters::of(CounterKind::PlusOne, 1);
            self.remove_prohibited(view.kinds, controller, &mut counter);
            result.riot = Some(riot::Preparation {
                remaining: riot
                    + usize::from(movement.before.card.keywords().contains(Keywords::RIOT)),
                can_add_counter: counter.plus_one != 0,
                haste: false,
            });
        }
        result.taps.extend(untaps);
        result.taps.extend(entry_tap::turn_land_tap_effects(
            game, controller, view.kinds,
        ));
        if result.taps.is_empty() && matches!(movement.intrinsic_entry_tapped(), EntryTapped::Never)
        {
            result.tapped = !taps.is_empty();
        } else {
            result.taps.extend(
                taps.into_iter()
                    .filter(|tap| tapped_by.insert(tap.source.card)),
            );
        }
        result
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Default)]
pub(super) struct Group {
    key: Option<(Player, Card, Option<CopyRecipe>)>,
    effects: Effects,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Group {
    pub(super) fn get(
        &mut self,
        game: &Game,
        sources: &Sources,
        movement: &entries::EntryMove,
    ) -> &Effects {
        let key = (
            movement.controller,
            movement.before.card,
            movement.before.copy_recipe,
        );
        if self.key != Some(key) || movement.copy_preparation.is_some() {
            self.effects = sources.effects(game, movement);
            self.key = movement.copy_preparation.is_none().then_some(key);
        }
        &self.effects
    }
}
