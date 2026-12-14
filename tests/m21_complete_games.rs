//! Complete deterministic games with the audited Core Set 2021 pool.
use rustmage::*;
use rustmage_core::engine::replacements::CreatureDamageShieldScope;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::ops::Range;

#[path = "support/complete_games.rs"]
mod complete_games;
use complete_games::*;

const SET: &str = include_str!("../data/sets/m21.json");
const DECKS: &str = include_str!("../data/decks/m21-set-only.json");

const SHRINE_DRAIN: &str = "Stone Fangs drained the current Shrine count";
const DOG_SEARCH: &str = "Houndmaster found a named Dog";
const DOG_SHIELD: &str = "Pack Leader installed a combat shield for Dogs";
const NONCOMBAT_PAYOFF: &str = "Opponent noncombat damage gave Pyreling power and double strike";
const COUNTER_AMPLIFICATION: &str = "Conclave Mentor increased a counter placement";
const LAND_SEARCH: &str = "A paid search put a basic land onto the battlefield";
const COUNTERED: &str = "A counterspell stopped an opposing spell";
const REANIMATED: &str = "An exact creature card returned from its owner's graveyard";
const PRIVATE_SEARCH: &str = "A committed private search moved a selected card";

#[derive(Default)]
struct CoreSetMechanics {
    receipts: Vec<Value>,
}

fn object(view: &Observation, id: CardId) -> Option<&ObjectView> {
    view.objects.iter().find(|entry| entry.id == id)
}

fn battlefield(view: &Observation, reference: ObjectRef) -> Option<&ObjectView> {
    object(view, reference.card).filter(|entry| {
        entry.reference == reference && entry.zone == Zone::Battlefield && !entry.phased_out
    })
}

fn controlled(view: &Observation, player: Player) -> impl Iterator<Item = &ObjectView> {
    view.objects.iter().filter(move |entry| {
        entry.zone == Zone::Battlefield && !entry.phased_out && entry.controller == player
    })
}

fn completed_item<'a>(before: &'a Observation, after: &Observation) -> Option<&'a SpellView> {
    before
        .resolving
        .as_ref()
        .or_else(|| before.stack.last())
        .filter(|item| {
            after
                .stack
                .iter()
                .chain(after.resolving.as_ref())
                .all(|current| current.id != item.id)
        })
}

fn shrine_count(view: &Observation, player: Player) -> usize {
    controlled(view, player)
        .filter(|entry| entry.has_subtype("Shrine"))
        .count()
}

fn life_delta(before: &Observation, after: &Observation, player: Player) -> i128 {
    after.players[player.index()].life - before.players[player.index()].life
}

fn new_incarnation(
    after: &Observation,
    reference: ObjectRef,
    destination: Zone,
) -> Option<&ObjectView> {
    object(after, reference.card)
        .filter(|entry| entry.reference != reference && entry.zone == destination)
}

impl CoreSetMechanics {
    fn note(&mut self, coverage: &mut Coverage, event: &'static str, effect: Value) {
        coverage.note(event);
        self.receipts
            .push(json!({"event": event, "result": effect}));
    }

    fn record_trigger(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        packet: &SpellView,
        source: ObjectRef,
        card: Card,
    ) {
        let player = packet.controller;
        let opponent = player.other();
        match card.name() {
            "Sanctum of Stone Fangs" => {
                let gain = life_delta(before, after, player);
                let loss = life_delta(before, after, opponent);
                if gain == 0 && loss == 0 {
                    return;
                }
                let count = shrine_count(before, player);
                assert!(count > 0);
                assert_eq!((gain, loss), (count as i128, -(count as i128)));
                self.note(
                    coverage,
                    SHRINE_DRAIN,
                    json!({
                        "ability": packet.id, "source": source, "turn": before.turn,
                        "controller": player, "shrines": count, "gained": gain, "lost": -loss,
                    }),
                );
            }
            "Pack Leader" => {
                for shield in after.creature_damage_shields.iter().filter(|shield| {
                    shield.source == source
                        && before
                            .creature_damage_shields
                            .iter()
                            .all(|old| old.id != shield.id)
                }) {
                    assert_eq!(shield.source_card, card);
                    assert_eq!(shield.controller, player);
                    assert_eq!(
                        shield.scope,
                        CreatureDamageShieldScope::CombatToControlledSubtype("Dog"),
                    );
                    self.note(
                        coverage,
                        DOG_SHIELD,
                        json!({
                            "ability": packet.id, "source": source, "shield": shield.id,
                            "controller": player, "turn": before.turn,
                        }),
                    );
                }
            }
            "Chandra's Pyreling" => {
                let Some(hit) = packet.damage_event else {
                    return;
                };
                let Some((old, new)) = battlefield(before, source).zip(battlefield(after, source))
                else {
                    return;
                };
                if old.power == new.power {
                    return;
                }
                assert_eq!(hit.player, opponent);
                assert!(!hit.combat && hit.amount > 0);
                assert_eq!(new.power - old.power, 1);
                assert!(new.keywords.contains(Keywords::DOUBLE_STRIKE));
                self.note(
                    coverage,
                    NONCOMBAT_PAYOFF,
                    json!({
                        "ability": packet.id, "pyreling": source, "dealer": hit.dealer,
                        "damaged_player": hit.player, "damage": hit.amount,
                        "power": [old.power, new.power],
                    }),
                );
            }
            "Wildwood Scourge" => {
                let Some((old, new)) = battlefield(before, source).zip(battlefield(after, source))
                else {
                    return;
                };
                let increase = new.counters.plus_one.saturating_sub(old.counters.plus_one);
                if increase > 0 {
                    self.note(
                        coverage,
                        "Wildwood Scourge added counters after another creature's placement",
                        json!({
                            "ability": packet.id, "hydra": source, "increase": increase,
                        }),
                    );
                }
            }
            "Archfiend's Vessel" => {
                let Some(exiled) = new_incarnation(after, source, Zone::Exile) else {
                    return;
                };
                let demons: Vec<_> = controlled(after, player)
                    .filter(|entry| {
                        entry.is_token()
                            && entry.has_subtype("Demon")
                            && battlefield(before, entry.reference).is_none()
                    })
                    .collect();
                assert_eq!(demons.len(), 1);
                let demon = demons[0];
                assert_eq!((demon.power, demon.toughness, demon.colors), (5, 5, 4));
                assert!(demon.keywords.contains(Keywords::FLYING));
                self.note(
                    coverage,
                    "A returned Vessel was exiled and made a flying Demon",
                    json!({
                        "ability": packet.id, "vessel": exiled.reference, "demon": demon.reference,
                    }),
                );
            }
            _ => {}
        }
    }

    fn record_counters(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        packet: &SpellView,
        source: ObjectRef,
        card: Card,
    ) {
        let player = packet.controller;
        let mentors: Vec<_> = controlled(before, player)
            .filter(|entry| entry.name == "Conclave Mentor")
            .map(|entry| entry.reference)
            .collect();
        if mentors.is_empty() {
            return;
        }
        let bonus = mentors.len() as u64;
        let paid_x = packet.x.map_or(0, u64::from);
        let count = match (packet.kind, card.name()) {
            (StackKind::Spell, "Wildwood Scourge") if paid_x != 0 => {
                let Some(entrant) = new_incarnation(after, source, Zone::Battlefield) else {
                    return;
                };
                assert_eq!(entrant.counters.plus_one, paid_x + bonus);
                self.note(coverage, COUNTER_AMPLIFICATION, json!({
                    "card": card.name(), "packet": packet.id, "mentors": mentors,
                    "creature": entrant.reference, "base": paid_x, "placed": entrant.counters.plus_one,
                }));
                return;
            }
            (StackKind::Spell, "Basri's Solidarity") => 1,
            (
                StackKind::TriggeredAbility { .. },
                "Pridemalkin" | "Basri's Acolyte" | "Basri's Lieutenant",
            ) => 1,
            _ => return,
        };
        for old in controlled(before, player).filter(|entry| {
            entry.is_creature()
                && (card.name() == "Basri's Solidarity"
                    || packet
                        .targets
                        .iter()
                        .any(|target| target.object == Some(entry.reference)))
        }) {
            if let Some(new) = battlefield(after, old.reference)
                && new.counters.plus_one > old.counters.plus_one
            {
                let placed = new.counters.plus_one - old.counters.plus_one;
                assert_eq!(placed, count + bonus);
                self.note(
                    coverage,
                    COUNTER_AMPLIFICATION,
                    json!({
                        "card": card.name(), "packet": packet.id, "mentors": mentors,
                        "creature": new.reference, "base": count, "placed": placed,
                    }),
                );
            }
        }
    }

    fn record_counterspell(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        packet: &SpellView,
        card: Card,
    ) {
        let [target] = packet.targets.as_slice() else {
            return;
        };
        let Some(victim) = before.stack.iter().find(|entry| {
            entry.kind == StackKind::Spell
                && entry.controller != packet.controller
                && match target.target {
                    Target::Stack(id) => entry.id == id,
                    Target::Spell(id) => entry.source_identity().is_some_and(|(source, _)| {
                        source.card == id && target.object.is_none_or(|object| object == source)
                    }),
                    _ => false,
                }
        }) else {
            return;
        };
        let Some((original, stopped)) = victim.source_identity() else {
            return;
        };
        if after.stack.iter().any(|entry| entry.id == victim.id) {
            return;
        }
        if let Some(discarded) = new_incarnation(after, original, Zone::Graveyard) {
            let tax = before
                .resolution_payment
                .as_ref()
                .map(|request| request.cost.generic);
            if card.name() == "Lofty Denial"
                && let Some(tax) = tax
            {
                let flyer = controlled(before, packet.controller)
                    .any(|entry| entry.is_creature() && entry.keywords.contains(Keywords::FLYING));
                assert_eq!(tax, if flyer { 4 } else { 1 });
            }
            self.note(
                coverage,
                COUNTERED,
                json!({
                    "card": card.name(), "answer": packet.id, "victim": victim.id,
                    "stopped": stopped.name(), "graveyard": discarded.reference, "tax": tax,
                }),
            );
        }
    }

    fn record_reanimation(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        packet: &SpellView,
        card: Card,
    ) {
        let [target] = packet.targets.as_slice() else {
            return;
        };
        let Some(reference) = target.object else {
            return;
        };
        let Some(old) = object(before, reference.card)
            .filter(|entry| entry.zone == Zone::Graveyard && entry.reference == reference)
        else {
            return;
        };
        if let Some(returned) = new_incarnation(after, reference, Zone::Battlefield) {
            assert!(old.card.is_creature() && returned.is_creature());
            assert_eq!(old.owner, packet.controller);
            assert_eq!(returned.controller, packet.controller);
            assert_eq!(returned.card, old.card);
            self.note(
                coverage,
                REANIMATED,
                json!({
                    "card": card.name(), "packet": packet.id, "creature": old.name,
                    "graveyard": reference, "battlefield": returned.reference,
                }),
            );
        }
    }

    fn record_search(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        if !matches!(
            action,
            Action::FinishSearch | Action::ChooseSearchBattlefield { .. }
        ) {
            return;
        }
        let Some(packet) = before.resolving.as_ref() else {
            return;
        };
        let Some((source, card)) = packet.source_identity() else {
            return;
        };
        let selected: Vec<_> = match action {
            Action::FinishSearch => {
                let Some(search) = &before.search_choice else {
                    return;
                };
                search
                    .selected
                    .iter()
                    .filter_map(|id| search.cards.iter().find(|entry| entry.id == *id))
                    .collect()
            }
            Action::ChooseSearchBattlefield { .. } => {
                let Some(distribution) = &before.search_distribution else {
                    return;
                };
                distribution.candidates.iter().collect()
            }
            _ => unreachable!("filtered search actions"),
        };
        let player = packet.controller;
        let player_index = player.index();
        let moved: Vec<_> = selected
            .iter()
            .copied()
            .filter(|old| old.zone == Zone::Library && old.owner == player)
            .filter_map(|old| {
                let new = object(after, old.id).filter(|entry| {
                    entry.reference != old.reference
                        && matches!(entry.zone, Zone::Hand | Zone::Battlefield)
                })?;
                Some((old, new))
            })
            .collect();
        if moved.is_empty() {
            return;
        }
        let left_library = before.players[player_index]
            .library_count
            .saturating_sub(after.players[player_index].library_count);
        assert!(left_library >= moved.len());
        self.note(
            coverage,
            PRIVATE_SEARCH,
            json!({
                "card": card.name(), "packet": packet.id, "chooser": before.viewer,
                "moved": moved.len(), "cards_left_library": left_library,
            }),
        );

        match card.name() {
            "Alpine Houndmaster" => {
                assert_eq!(moved.len(), selected.len());
                let mut names = BTreeSet::new();
                for (old, new) in moved {
                    assert_eq!(new.zone, Zone::Hand);
                    assert_eq!(new.owner, player);
                    assert_eq!(old.card, new.card);
                    assert!(new.has_subtype("Dog"));
                    assert!(matches!(new.name, "Alpine Watchdog" | "Igneous Cur"));
                    assert!(names.insert(new.name));
                    assert!(after.known_hand.contains(&new.reference));
                }
                self.note(coverage, DOG_SEARCH, json!({
                    "source": source, "ability": packet.id, "controller": player, "found": names,
                }));
            }
            "Fabled Passage" | "Cultivate" => {
                let lands = controlled(after, player)
                    .filter(|entry| entry.kinds & 2 != 0)
                    .count();
                let mut battlefield_land = None;
                let mut hand_land = None;
                for (old, new) in moved {
                    assert!(old.card.is_basic_land() && new.card.is_basic_land());
                    assert_eq!(old.card, new.card);
                    if new.zone == Zone::Battlefield {
                        assert_eq!(new.controller, player);
                        assert_eq!(new.tapped, card.name() == "Cultivate" || lands < 4);
                        assert!(battlefield_land.replace(new).is_none());
                    } else {
                        assert_eq!(card.name(), "Cultivate");
                        assert!(after.known_hand.contains(&new.reference));
                        assert!(hand_land.replace(new.reference).is_none());
                    }
                }
                if let Some(land) = battlefield_land {
                    if let Action::ChooseSearchBattlefield { card } = action {
                        assert_eq!(land.id, *card);
                    }
                    self.note(coverage, LAND_SEARCH, json!({
                        "card": card.name(), "packet": packet.id, "land": land.reference, "lands": lands,
                        "tapped": land.tapped, "land_in_hand": hand_land,
                    }));
                }
            }
            _ => {}
        }
    }

    fn record_protected_combat_damage(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        if !matches!(action, Action::AssignDamage { .. })
            || !matches!(after.decision, "priority" | "order_triggers" | "targets")
            || before.creature_damage_shields.is_empty()
        {
            return;
        }
        // More than one assignment can share a batch. Some forced assignments
        // resolve with priority passes and supply no observable assignment.
        for hit in &before.damage_assigned {
            let Target::Card(recipient) = hit.target else {
                continue;
            };
            let Some(old) = object(before, recipient) else {
                continue;
            };
            if !hit.combat || !hit.preventable || hit.amount <= 0 || !old.has_subtype("Dog") {
                continue;
            }
            let Some(shield) = before.creature_damage_shields.iter().find(|shield| {
                shield.controller == old.controller
                    && shield.scope == CreatureDamageShieldScope::CombatToControlledSubtype("Dog")
            }) else {
                continue;
            };
            if battlefield(after, old.reference).is_some_and(|new| new.damage == old.damage) {
                let dealt = |view: &Observation| {
                    view.permanent_damage_history
                        .iter()
                        .find(|row| {
                            row.recipient == old.reference && row.source == hit.source.reference
                        })
                        .map_or(0, |row| row.amount)
                };
                if dealt(before) == dealt(after) {
                    self.note(coverage, "A shielded Dog took no assigned combat damage", json!({
                        "shield": shield.id, "dog": old.reference, "dealer": hit.source.reference,
                        "assigned": hit.amount,
                    }));
                }
            }
        }
    }

    fn record_land_play(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        let Action::PlayLand { card } = action else {
            return;
        };
        let player = before.viewer;
        let Some(top) = before.known_library_top[player.index()]
            .as_ref()
            .filter(|top| top.object.card == *card)
        else {
            return;
        };
        if let Some(radha) =
            controlled(before, player).find(|entry| entry.name == "Radha, Heart of Keld")
            && let Some(land) = new_incarnation(after, top.object, Zone::Battlefield)
        {
            assert_eq!(land.controller, player);
            assert_eq!(land.card, top.card);
            self.note(
                coverage,
                "Radha allowed the known top land to be played",
                json!({
                    "radha": radha.reference, "top": top.object, "land": land.reference,
                }),
            );
        }
    }

    fn record_shrine_choice(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        let Some(packet) = before.resolving.as_ref() else {
            return;
        };
        let Some((source, card)) = packet.source_identity() else {
            return;
        };
        let player = packet.controller;
        match (action, card.name()) {
            (Action::ChooseMana { production }, "Sanctum of Fruitful Harvest") => {
                let count = shrine_count(before, player) as u32;
                let pool = player.index();
                assert_eq!(production.iter().sum::<u32>(), count);
                assert_eq!(production[5], 0);
                assert_eq!(
                    production.iter().filter(|&&value| value > 0).count(),
                    usize::from(count > 0)
                );
                assert_eq!(
                    after.players[pool].mana,
                    std::array::from_fn(
                        |index| before.players[pool].mana[index] + production[index]
                    ),
                );
                if count > 0 {
                    self.note(coverage, "Fruitful Harvest produced its Shrine count in one color", json!({
                        "source": source, "ability": packet.id, "shrines": count, "mana": production,
                    }));
                }
            }
            (Action::FinishSearch, "Sanctum of All") => {
                let Some(search) = &before.zone_search else {
                    return;
                };
                let Some(selected) = search.selected else {
                    return;
                };
                let Some(entrance) = new_incarnation(after, selected, Zone::Battlefield) else {
                    return;
                };
                assert_eq!(entrance.controller, player);
                assert!(entrance.has_subtype("Shrine"));
                self.note(
                    coverage,
                    "Sanctum of All put a chosen Shrine onto the battlefield",
                    json!({
                        "source": source, "ability": packet.id, "chosen": entrance.reference,
                        "searched_library": search.library, "searched_graveyard": search.graveyard,
                    }),
                );
            }
            _ => {}
        }
    }
}

impl Mechanics for CoreSetMechanics {
    fn preferred_action(&self, before: &Observation, actions: &[Action]) -> Option<usize> {
        let search = before.zone_search.as_ref()?;
        // A combined-zone search keeps offering alternatives to its single selection.
        // Commit the selected card before the smoke policy can replace it again.
        search.selected?;
        actions
            .iter()
            .position(|action| *action == Action::FinishSearch)
    }

    fn record(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        self.record_search(coverage, before, after, action);
        self.record_land_play(coverage, before, after, action);
        self.record_protected_combat_damage(coverage, before, after, action);
        self.record_shrine_choice(coverage, before, after, action);
        let Some(packet) = completed_item(before, after) else {
            return;
        };
        let Some((source, card)) = packet.source_identity() else {
            return;
        };
        if matches!(packet.kind, StackKind::TriggeredAbility { .. }) {
            self.record_trigger(coverage, before, after, packet, source, card);
        }
        if matches!(
            card.name(),
            "Basri's Solidarity"
                | "Wildwood Scourge"
                | "Pridemalkin"
                | "Basri's Acolyte"
                | "Basri's Lieutenant"
        ) {
            self.record_counters(coverage, before, after, packet, source, card);
        }
        match card.name() {
            "Cancel" | "Lofty Denial" => {
                self.record_counterspell(coverage, before, after, packet, card)
            }
            "Rise Again" | "Obsessive Stitcher" => {
                self.record_reanimation(coverage, before, after, packet, card);
            }
            _ => {}
        }
    }

    fn receipts(&self) -> Option<&[Value]> {
        Some(&self.receipts)
    }
}

fn run_complete_games(pair_indices: Range<usize>, required_events: &[&str]) -> WorkloadCoverage {
    let set = members(SET, 285);
    let workload: Workload = serde_json::from_str(DECKS).unwrap();
    let decks: BTreeSet<_> = workload
        .pairings
        .iter()
        .flat_map(|pair| [&pair.p0, &pair.p1])
        .collect();
    assert_eq!((decks.len(), workload.pairings.len()), (6, 6));
    let expected_games = 4 * pair_indices.len();
    let mut coverage = WorkloadCoverage::default();
    for pair in pair_indices {
        run_pair::<CoreSetMechanics>("m21", &workload, &set, pair, &mut coverage);
    }
    assert_eq!(coverage.games, expected_games);
    assert!(coverage.private_branches > 0);
    for &event in required_events {
        assert!(
            coverage.events.contains_key(event),
            "Core Set 2021 games did not exercise {event}"
        );
    }
    coverage
}

#[test]
fn core_set_2021_complete_games_shrines_and_fliers() {
    let coverage = run_complete_games(0..1, &[LAND_SEARCH, COUNTERED, PRIVATE_SEARCH]);
    assert_eq!(coverage.cast_colors, 31);
}

#[test]
fn core_set_2021_complete_games_five_matchups() {
    run_complete_games(
        1..6,
        &[
            SHRINE_DRAIN,
            DOG_SEARCH,
            DOG_SHIELD,
            NONCOMBAT_PAYOFF,
            COUNTER_AMPLIFICATION,
            REANIMATED,
        ],
    );
}

#[test]
fn every_core_set_2021_identity_is_playable() {
    for (name, oracle) in members(SET, 285) {
        let card = Card::from_name(&name).unwrap_or_else(|| panic!("missing {name}"));
        assert_eq!(card.info().oracle_id, Some(oracle.as_str()));
        assert!(card.is_supported(), "gated {name}");
    }
}
