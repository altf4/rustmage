//! Constructed Ikoria games, with state-based evidence for each mechanic.
use rustmage::*;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::ops::Range;

#[path = "support/complete_games.rs"]
mod complete_games;
use complete_games::*;

const SET: &str = include_str!("../data/sets/iko.json");
const DECKS: &str = include_str!("../data/decks/iko-set-only.json");

const REVEAL: &str = "Companion revealed before opening hands";
const FETCH: &str = "Companion moved to hand as a special action";
const CAST: &str = "The designated companion was cast";
const MERGE: &str = "Mutation merged two creatures";
const REPEAT: &str = "An already merged creature mutated again";
const ABOVE: &str = "Mutating spell placed on top";
const BELOW: &str = "Mutating spell placed underneath";
const DEPART: &str = "Merged components separated";
const CYCLE: &str = "A cycling activation drew a card";
const REWARD: &str = "Cycling triggered a life change or a counter";
const MUTATION_REWARD: &str = "Mutation produced a token, draw, counter or land";
const COUNTER: &str = "A keyword counter granted its ability";
const HUMAN: &str = "A Human creature token entered";
const TRIBAL: &str = "Attacking Human enlarged a second Human";

fn exact(view: &Observation, r: ObjectRef) -> Option<&ObjectView> {
    view.objects.iter().find(|o| o.reference == r)
}

fn body(view: &Observation, player: Player) -> impl Iterator<Item = &ObjectView> {
    view.objects
        .iter()
        .filter(move |o| o.zone == Zone::Battlefield && o.controller == player && !o.phased_out)
}

fn completed<'a>(before: &'a Observation, after: &Observation) -> Option<&'a SpellView> {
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

#[derive(Default)]
struct Ikoria {
    receipts: Vec<Value>,
    taken: [Option<CardId>; 2],
    cycling: BTreeSet<u64>,
}

impl Ikoria {
    fn note(&mut self, coverage: &mut Coverage, event: &'static str, facts: Value) {
        coverage.note(event);
        self.receipts.push(json!({"event":event,"evidence":facts}));
    }

    fn record_companion(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        let player = before.viewer;
        let index = player.index();
        match action {
            Action::ChooseCompanion { index: Some(slot) } => {
                let selected = before.owned_outside.as_ref().unwrap()[index]
                    .as_ref()
                    .unwrap()[usize::from(*slot)];
                assert!(before.players.iter().all(|p| p.hand_count == 0));
                let public = after.companions.as_ref().unwrap()[index].unwrap();
                assert_eq!(public.card, selected);
                assert!(public.outside && !public.action_taken);
                self.note(
                    coverage,
                    REVEAL,
                    json!({"player":player,"card":selected.name(),"slot":slot}),
                );
            }
            Action::ChooseCompanion { index: None } => {
                // Every sideboard here contains one eligible card. A decline
                // with a populated pool would hide an invalid starting deck.
                assert!(
                    before
                        .owned_outside
                        .as_ref()
                        .is_none_or(|pool| pool[index].is_none())
                );
            }
            Action::PayCompanion { payment } => {
                assert_eq!(payment.iter().sum::<u32>(), 3);
                let designated = before.companions.as_ref().unwrap()[index].unwrap();
                assert!(designated.outside && !designated.action_taken);
                let public = after.companions.as_ref().unwrap()[index].unwrap();
                assert!(!public.outside && public.action_taken);
                assert_eq!(public.card, designated.card);
                assert!(before.stack.is_empty() && after.stack.is_empty());
                assert_eq!(
                    after.players[index].hand_count,
                    before.players[index].hand_count + 1
                );
                let new = after
                    .objects
                    .iter()
                    .find(|o| {
                        o.zone == Zone::Hand
                            && o.owner == player
                            && o.card == public.card
                            && exact(before, o.reference).is_none()
                    })
                    .unwrap();
                assert!(self.taken[index].replace(new.id).is_none());
                self.note(
                    coverage,
                    FETCH,
                    json!({
                        "player": player, "card": public.card.name(),
                        "hand": new.reference, "payment": payment,
                    }),
                );
            }
            _ => {}
        }
        for item in &after.stack {
            if item.kind != StackKind::Spell
                || item.is_copy
                || before.stack.iter().any(|old| old.id == item.id)
            {
                continue;
            }
            if let Some((r, card)) = item.source_identity() {
                let owner = item.controller.index();
                if self.taken[owner] == Some(r.card) {
                    self.taken[owner] = None;
                    assert_eq!(
                        after.companions.as_ref().unwrap()[owner].unwrap().card,
                        card
                    );
                    self.note(
                        coverage,
                        CAST,
                        json!({"card":card.name(),"object":r,"item":item.id}),
                    );
                    coverage.note(card.name());
                }
            }
        }
    }

    fn record_merges(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        if let Action::ChooseMutationPlacement { on_top } = action {
            let placement = before.mutation_placement.as_ref().unwrap();
            let target = placement.target;
            let existing = before.merged_permanents.iter().find(|m| m.object == target);
            let old = existing.map_or(1, |m| m.components.len());
            let merged = after
                .merged_permanents
                .iter()
                .find(|m| m.object == target)
                .unwrap();
            assert_eq!(merged.components.len(), old + 1);
            let index = if *on_top { 0 } else { old };
            let part = merged.components[index];
            assert_eq!(part.object.card, placement.spell.card);
            let offset = usize::from(*on_top);
            if let Some(previous) = existing {
                assert_eq!(
                    &merged.components[offset..offset + old],
                    &previous.components
                );
            } else {
                assert_eq!(merged.components[offset].object, target);
            }
            coverage.note(if *on_top { ABOVE } else { BELOW });
            self.note(
                coverage,
                if old == 1 { MERGE } else { REPEAT },
                json!({
                    "host": target, "on_top": on_top, "size": old + 1,
                    "card": part.card.unwrap().name(), "component": part.object,
                }),
            );
        }
        for old in &before.merged_permanents {
            if after
                .merged_permanents
                .iter()
                .any(|m| m.object == old.object)
            {
                continue;
            }
            let separated: Vec<_> = old
                .components
                .iter()
                .filter_map(|part| {
                    after
                        .objects
                        .iter()
                        .find(|o| {
                            o.id == part.object.card
                                && o.reference != part.object
                                && matches!(o.zone, Zone::Graveyard | Zone::Exile)
                        })
                        .map(|o| (o.reference, o.zone))
                })
                .collect();
            if separated.len() >= 2 {
                self.note(
                    coverage,
                    DEPART,
                    json!({"host":old.object,"moved":separated}),
                );
            }
        }
    }

    fn record_cycling(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
    ) {
        for row in &after.cycling_history {
            let previous = before
                .cycling_history
                .iter()
                .find(|prior| prior.player == row.player && prior.name == row.name)
                .map_or(0, |prior| prior.count);
            if row.count <= previous {
                continue;
            }
            assert_eq!(row.count, previous + 1);
            let packet = after
                .stack
                .iter()
                .find(|item| {
                    matches!(item.kind, StackKind::ActivatedAbility { .. })
                        && item.controller == row.player
                        && item
                            .source_identity()
                            .is_some_and(|(_, c)| c.name() == row.name)
                        && !before.stack.iter().any(|old| old.id == item.id)
                })
                .expect("paid cycling has an activated stack item");
            self.cycling.insert(packet.id);
        }
        let Some(item) = completed(before, after) else {
            return;
        };
        let Some((source, card)) = item.source_identity() else {
            return;
        };
        let p = item.controller;
        let us = p.index();
        let them = p.other().index();
        let drew =
            after.players[us].cards_drawn_this_turn > before.players[us].cards_drawn_this_turn;
        let gained = exact(before, source)
            .zip(exact(after, source))
            .is_some_and(|(a, b)| b.counters.plus_one > a.counters.plus_one);
        if self.cycling.remove(&item.id) && drew {
            self.note(
                coverage,
                CYCLE,
                json!({
                    "card": card.name(), "player": p, "item": item.id,
                    "draws": after.players[us].cards_drawn_this_turn,
                }),
            );
        }
        if !matches!(item.kind, StackKind::TriggeredAbility { .. }) {
            return;
        }
        let triggered = match card.name() {
            "Drannith Healer" => after.players[us].life > before.players[us].life,
            "Drannith Stinger" => after.players[them].life < before.players[them].life,
            "Flourishing Fox" => gained,
            _ => false,
        };
        if triggered {
            self.note(
                coverage,
                REWARD,
                json!({
                    "source": source, "card": card.name(), "item": item.id, "counter": gained,
                    "life": [before.players[us].life, after.players[us].life],
                    "opponent": [before.players[them].life, after.players[them].life],
                }),
            );
        }
        if card.name() == "Perimeter Sergeant"
            && body(after, p).any(|o| {
                o.reference != source
                    && o.has_subtype("Human")
                    && exact(before, o.reference).is_some_and(|old| o.power > old.power)
            })
        {
            self.note(coverage, TRIBAL, json!({"source":source,"item":item.id}));
        }
        let mutator = before.merged_permanents.iter().find(|m| m.object == source);
        let Some(merged) = mutator else { return };
        let components: Vec<_> = merged
            .components
            .iter()
            .filter_map(|part| part.card.map(|c| c.name()))
            .collect();
        let token =
            body(after, p).any(|o| o.token.is_some() && exact(before, o.reference).is_none());
        let land = body(after, p).any(|o| {
            o.card.is_land()
                && exact(before, o.reference).is_none_or(|b| b.zone != Zone::Battlefield)
        });
        if (drew && components.contains(&"Dreamtail Heron"))
            || (token
                && components
                    .iter()
                    .any(|c| matches!(*c, "Cubwarden" | "Trumpeting Gnarr")))
            || (land && components.contains(&"Migratory Greathorn"))
            || (gained
                && components
                    .iter()
                    .any(|c| matches!(*c, "Glowstone Recluse" | "Mysterious Egg" | "Vulpikeet")))
        {
            self.note(
                coverage,
                MUTATION_REWARD,
                json!({
                    "host": source, "cards": components, "item": item.id,
                    "draw": drew, "token": token, "land": land, "counter": gained,
                }),
            );
        }
    }
}

impl Mechanics for Ikoria {
    fn preferred_action(&self, before: &Observation, actions: &[Action]) -> Option<usize> {
        // Give a paid companion and mutation routes a chance before a normal
        // cast uses the same mana. Use only the acting player's public API.
        if actions.iter().any(|a| matches!(a, Action::PlayLand { .. })) {
            return None;
        }
        if before.mutation_placement.is_some() {
            let put_above = (before.turn / 2).is_multiple_of(2);
            return actions.iter().position(
                |a| matches!(a,Action::ChooseMutationPlacement{on_top} if *on_top==put_above),
            );
        }
        if let Some(id) = self.taken[before.viewer.index()]
            && let Some(i) = actions.iter().position(
                |a| matches!(a,Action::Cast {card,..}|Action::AnnounceCast{card} if *card==id),
            )
        {
            return Some(i);
        }
        if let Some(i) = actions
            .iter()
            .position(|a| matches!(a, Action::BeginCompanion))
        {
            return Some(i);
        }
        if let Some(i) = actions
            .iter()
            .position(|a| matches!(a, Action::AnnounceMutate { .. }))
        {
            return Some(i);
        }
        let payoff = body(before, before.viewer).any(|o| {
            matches!(
                o.card.name(),
                "Flourishing Fox" | "Drannith Healer" | "Drannith Stinger" | "Valiant Rescuer"
            )
        });
        if payoff {
            return actions.iter().position(|a| {
                matches!(a, Action::AnnounceActivate { card, .. } if before.objects.iter()
                    .any(|o| o.id == *card && o.zone == Zone::Hand))
            });
        }
        None
    }

    fn record(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        self.record_companion(coverage, before, after, action);
        self.record_merges(coverage, before, after, action);
        self.record_cycling(coverage, before, after);
        for o in after.objects.iter().filter(|o| o.zone == Zone::Battlefield) {
            let previous = exact(before, o.reference);
            if previous.is_none() && o.token.is_some() && o.has_subtype("Human") {
                self.note(
                    coverage,
                    HUMAN,
                    json!({"token":o.reference,"controller":o.controller,"turn":after.turn}),
                );
            }
            if o.counters.is_empty() || previous.is_some_and(|b| b.counters == o.counters) {
                continue;
            }
            for (kind, keyword) in [
                (CounterKind::Flying, Keywords::FLYING),
                (CounterKind::Hexproof, Keywords::HEXPROOF),
                (CounterKind::Deathtouch, Keywords::DEATHTOUCH),
                (CounterKind::FirstStrike, Keywords::FIRST_STRIKE),
                (CounterKind::Menace, Keywords::MENACE),
                (CounterKind::Lifelink, Keywords::LIFELINK),
                (CounterKind::Trample, Keywords::TRAMPLE),
                (CounterKind::Vigilance, Keywords::VIGILANCE),
                (CounterKind::Reach, Keywords::REACH),
            ] {
                if o.counters.get(kind) > 0
                    && o.keywords.contains(keyword)
                    && previous
                        .is_none_or(|b| b.counters.get(kind) == 0 && !b.keywords.contains(keyword))
                {
                    self.note(
                        coverage,
                        COUNTER,
                        json!({
                            "card": o.card.name(), "object": o.reference,
                            "counter": kind, "turn": after.turn,
                        }),
                    );
                }
            }
        }
    }

    fn receipts(&self) -> Option<&[Value]> {
        Some(&self.receipts)
    }
}

fn matches(pairs: Range<usize>, required: &[&str]) -> WorkloadCoverage {
    let pool = members(SET, 265);
    let workload: Workload = serde_json::from_str(DECKS).unwrap();
    assert_eq!(workload.pairings.len(), 8);
    let used: BTreeSet<_> = workload
        .pairings
        .iter()
        .flat_map(|p| [&p.p0, &p.p1])
        .collect();
    assert_eq!(used.len(), 12);
    let mut coverage = WorkloadCoverage::default();
    let games = pairs.len() * 4;
    for pair in pairs {
        run_pair::<Ikoria>("iko", &workload, &pool, pair, &mut coverage);
    }
    assert_eq!(coverage.games, games);
    assert_eq!(coverage.private_branches, games);
    for event in required.iter().chain(&[ABOVE, BELOW]) {
        assert!(
            coverage.events.contains_key(event),
            "missing {event}, saw {:?}",
            coverage.events
        );
    }
    coverage
}

#[test]
fn ikoria_matches_mutation_cycling_and_parity() {
    let coverage = matches(
        0..2,
        &[
            REVEAL,
            FETCH,
            CAST,
            MERGE,
            REPEAT,
            CYCLE,
            REWARD,
            MUTATION_REWARD,
            "Umori, the Collector",
            "Lurrus of the Dream-Den",
            "Gyruda, Doom of Depths",
            "Obosh, the Preypiercer",
        ],
    );
    assert_eq!(coverage.cast_colors, 31);
}
#[test]
fn ikoria_matches_large_creatures_and_activated_abilities() {
    matches(
        2..4,
        &[
            REVEAL,
            FETCH,
            CAST,
            MERGE,
            COUNTER,
            "Kaheera, the Orphanguard",
            "Keruga, the Macrosage",
            "Yorion, Sky Nomad",
            "Zirda, the Dawnwaker",
        ],
    );
}
#[test]
fn ikoria_matches_singletons_humans_and_keyword_counters() {
    let coverage = matches(
        4..6,
        &[
            REVEAL,
            FETCH,
            CAST,
            HUMAN,
            COUNTER,
            TRIBAL,
            "Jegantha, the Wellspring",
            "Lutri, the Spellchaser",
        ],
    );
    assert_eq!(coverage.cast_colors, 31);
}
#[test]
fn ikoria_matches_merged_departures_and_cycling_payoffs() {
    matches(
        6..8,
        &[MERGE, DEPART, MUTATION_REWARD, CYCLE, REWARD, HUMAN],
    );
}

#[test]
fn every_ikoria_identity_has_a_playable_definition() {
    for (name, oracle) in members(SET, 265) {
        let card = Card::from_name(&name).unwrap_or_else(|| panic!("missing {name}"));
        assert_eq!(card.info().oracle_id, Some(oracle.as_str()));
        assert!(card.is_supported(), "gated {name}");
    }
}
