//! Causal mechanic receipts from complete Aether Revolt constructed games.
use rustmage::*;
use rustmage_core::cards::{CounterKind, Instruction, PLANESWALKER_KIND, PlayerCounterKind};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

#[path = "support/complete_games.rs"]
mod complete_games;
use complete_games::*;

const AER: &str = include_str!("../data/sets/aer.json");
const AKH: &str = include_str!("../data/sets/akh.json");
const DECKS: &str = include_str!("../data/decks/aer-set-with-basics.json");
const AER_MEMBERS: usize = 194;
const BASIC_NAMES: [&str; 5] = ["Plains", "Island", "Swamp", "Mountain", "Forest"];

const REVOLT: &str = "A real friendly departure enabled a resolved end-step revolt trigger";
const ENERGY: &str = "A combat trigger spent two energy and created its Servo";
const IMPROVISE: &str = "A cast spell tapped exact artifact contributors for improvise";
const CREW: &str = "A Vehicle attacked after resolving Crew paid by creatures";
const LOYALTY_CREW: &str = "Heart of Kiran paid Crew with one loyalty counter and no creature taps";
const RAGAVAN: &str = "Kari Zev's exact Ragavan token entered attacking";

#[derive(Default)]
struct AetherRevoltMechanics {
    events: BTreeSet<&'static str>,
    receipts: Vec<Value>,
    departure_turn: Option<u32>,
    departures: [Option<ObjectRef>; 2],
}

fn object(view: &Observation, id: CardId) -> Option<&ObjectView> {
    view.objects.iter().find(|row| row.id == id)
}

fn exact(view: &Observation, reference: ObjectRef) -> Option<&ObjectView> {
    object(view, reference.card).filter(|row| row.reference == reference)
}

fn packet_name(packet: &SpellView) -> Option<&'static str> {
    packet.source_identity().map(|(_, card)| card.name())
}

fn finished<'a>(
    before: &'a Observation,
    after: &Observation,
    action: &Action,
) -> Option<&'a SpellView> {
    let packet = if let Some(packet) = &before.resolving {
        packet
    } else if matches!(action, Action::Pass) {
        before.stack.last()?
    } else {
        return None;
    };
    (after
        .resolving
        .as_ref()
        .is_none_or(|still| still.id != packet.id)
        && after.stack.iter().all(|still| still.id != packet.id))
    .then_some(packet)
}

fn energy(view: &Observation, player: Player) -> u64 {
    view.players[player.index()]
        .other_counters
        .iter()
        .find(|counter| counter.kind == PlayerCounterKind::Energy)
        .map_or(0, |counter| counter.count)
}

fn has_revolt_trigger(name: &str) -> bool {
    matches!(name, "Hidden Stockpile" | "Solemn Recruit")
}

fn energy_attack_trigger(name: &str) -> bool {
    matches!(name, "Aether Chaser" | "Aether Swooper" | "Aether Poisoner")
}

fn walker(row: &ObjectView) -> bool {
    row.zone == Zone::Battlefield
        && row.kinds & PLANESWALKER_KIND != 0
        && row.counters.get(CounterKind::Loyalty) > 0
}

fn new_token<'a>(
    before: &Observation,
    after: &'a Observation,
    player: Player,
    name: &str,
) -> Option<&'a ObjectView> {
    after.objects.iter().find(|row| {
        row.zone == Zone::Battlefield
            && row.controller == player
            && row.is_token()
            && row.name() == name
            && exact(before, row.reference).is_none()
    })
}

impl AetherRevoltMechanics {
    fn note(&mut self, coverage: &mut Coverage, event: &'static str, details: Value) {
        if self.events.insert(event) {
            coverage.note(event);
            self.receipts
                .push(json!({"event": event, "details": details}));
        }
    }

    fn record_departures(&mut self, before: &Observation, after: &Observation) {
        if self.departure_turn != Some(after.turn) {
            self.departure_turn = Some(after.turn);
            self.departures = [None; 2];
        }
        if before.turn != after.turn
            || self.events.contains(REVOLT)
            || self.departures.iter().all(Option::is_some)
        {
            return;
        }
        let survivors: BTreeSet<_> = after
            .objects
            .iter()
            .filter(|row| matches!(row.zone, Zone::Battlefield | Zone::PhasedOut))
            .map(|row| row.reference)
            .collect();
        for row in before
            .objects
            .iter()
            .filter(|row| row.zone == Zone::Battlefield)
        {
            if !survivors.contains(&row.reference) {
                self.departures[row.controller.index()].get_or_insert(row.reference);
            }
        }
    }

    fn record_payment(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        let Some(announced) = before.announcing.as_ref() else {
            return;
        };
        let Some(packet) = after.stack.iter().find(|packet| packet.id == announced.id) else {
            return;
        };
        if matches!(action, Action::PayCosts { .. })
            && packet.kind == StackKind::Spell
            && !packet.is_copy
            && let Some(choice) = &before.improvise_choice
            && !choice.selected.is_empty()
            && choice.selected.iter().all(|&contributor| {
                exact(before, contributor).is_some_and(|row| {
                    row.zone == Zone::Battlefield
                        && !row.tapped
                        && row.kinds & 16 != 0
                        && row.controller == packet.controller
                }) && exact(after, contributor).is_some_and(|row| row.tapped)
            })
        {
            self.note(
                coverage,
                IMPROVISE,
                json!({
                    "spell": choice.spell, "name": packet_name(packet), "packet": packet.id,
                    "artifacts": choice.selected,
                }),
            );
        }
        if let Action::ChooseAdditionalCost {
            object: planeswalker,
        } = action
            && let Some(choice) = &before.crew_choice
            && let Some(source) = exact(before, choice.source)
            && source.name() == "Heart of Kiran"
            && packet
                .source_identity()
                .is_some_and(|(vehicle, _)| vehicle == choice.source)
            && packet
                .crew
                .as_ref()
                .is_some_and(|crew| crew.contributors.is_empty())
            && let (Some(old), Some(new)) =
                (exact(before, *planeswalker), exact(after, *planeswalker))
            && walker(old)
            && old.controller == packet.controller
            && old.tapped == new.tapped
            && old.counters.get(CounterKind::Loyalty).checked_sub(1)
                == Some(new.counters.get(CounterKind::Loyalty))
        {
            self.note(coverage, LOYALTY_CREW, json!({
                "vehicle": choice.source, "planeswalker": planeswalker, "walker_name": old.name(),
                "packet": packet.id, "loyalty_before": old.counters.get(CounterKind::Loyalty),
                "loyalty_after": new.counters.get(CounterKind::Loyalty),
            }));
        }
    }

    fn record_resolution(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        let Some(packet) = finished(before, after, action) else {
            return;
        };
        if !matches!(packet.kind, StackKind::TriggeredAbility { .. }) {
            return;
        }
        let Some((source, definition)) = packet.source_identity() else {
            return;
        };
        let player = packet.controller;
        let name = definition.name();
        if before.step == Step::End
            && has_revolt_trigger(name)
            && let Some(departed) = self.departures[player.index()]
        {
            let outcome = match name {
                "Hidden Stockpile" => new_token(before, after, player, "Servo Token")
                    .map(|token| json!({"servo": token.reference})),
                "Solemn Recruit" => exact(before, source)
                    .zip(exact(after, source))
                    .filter(|(old, new)| old.counters.plus_one < new.counters.plus_one)
                    .map(|(_, row)| json!({"plus_one": row.counters.plus_one})),
                _ => None,
            };
            if let Some(outcome) = outcome {
                self.note(
                    coverage,
                    REVOLT,
                    json!({
                        "packet": packet.id, "source": source, "name": name,
                        "departed": departed, "turn": before.turn, "outcome": outcome,
                    }),
                );
            }
        }
        if matches!(action, Action::ChooseOptional { accept: true })
            && energy_attack_trigger(name)
            && energy(before, player).checked_sub(2) == Some(energy(after, player))
            && let Some(servo) = new_token(before, after, player, "Servo Token")
        {
            self.note(
                coverage,
                ENERGY,
                json!({
                    "packet": packet.id, "source": source, "name": name, "servo": servo.reference,
                    "energy_before": energy(before, player), "energy_after": energy(after, player),
                }),
            );
        }
        if name == "Kari Zev, Skyship Raider"
            && let Some(token) = new_token(before, after, player, "Ragavan")
            && token.attacking
        {
            self.note(
                coverage,
                RAGAVAN,
                json!({
                    "packet": packet.id, "source": source, "token": token.reference,
                    "turn": before.turn,
                }),
            );
        }
    }
}

impl Mechanics for AetherRevoltMechanics {
    fn preferred_action(&self, before: &Observation, actions: &[Action]) -> Option<usize> {
        let missing = |event| !self.events.contains(event);
        let player = before.viewer;
        let own = || {
            before
                .objects
                .iter()
                .filter(|row| row.zone == Zone::Battlefield && row.controller == player)
        };
        if before.crew_choice.is_some() {
            if missing(LOYALTY_CREW)
                && let Some(index) = actions.iter().position(|action| {
                    matches!(action, Action::ChooseAdditionalCost { object } if exact(before, *object).is_some_and(walker))
                })
            {
                return Some(index);
            }
            return actions
                .iter()
                .position(|action| *action == Action::FinishCrew)
                .or_else(|| {
                    actions
                        .iter()
                        .position(|action| matches!(action, Action::ChooseCrewer { .. }))
                });
        }
        let crew_ready = |card: CardId, ability: u16| {
            object(before, card).is_some_and(|row| {
                !row.is_creature()
                    && !row.summoning_sick
                    && !row.tapped
                    && row
                        .card
                        .activation(ability)
                        .program
                        .iter()
                        .any(|op| matches!(op, Instruction::Crew { .. }))
            })
        };
        if before.active == player && before.step == Step::BeginCombat && before.stack.is_empty() {
            if missing(LOYALTY_CREW) && own().any(walker)
                && let Some(index) = actions.iter().position(|action| {
                    matches!(action, Action::AnnounceActivate { card, ability, .. }
                        if crew_ready(*card, *ability)
                            && object(before, *card).is_some_and(|row| row.name() == "Heart of Kiran"))
                })
            {
                return Some(index);
            }
            if missing(CREW) {
                if before.crewed_vehicles.iter().any(|crew| {
                    crew.resolved
                        && !crew.contributors.is_empty()
                        && exact(before, crew.vehicle).is_some_and(|row| {
                            row.is_creature() && !row.tapped && !row.summoning_sick
                        })
                }) {
                    return actions.iter().position(|action| *action == Action::Pass);
                }
                if let Some(index) = actions.iter().position(|action| {
                    matches!(action, Action::AnnounceActivate { card, ability, .. } if crew_ready(*card, *ability))
                }) {
                    return Some(index);
                }
            }
        }
        if missing(IMPROVISE)
            && before
                .announcing
                .as_ref()
                .and_then(SpellView::source_identity)
                .is_some_and(|(_, card)| card.has_improvise())
            && let Some(index) = actions.iter().position(|action| {
                matches!(
                    action,
                    Action::BeginImprovise | Action::ChooseImproviser { .. }
                )
            })
        {
            return Some(index);
        }
        if missing(REVOLT) && before.active == player && before.stack.is_empty()
            && matches!(before.step, Step::Main1 | Step::Main2)
            && self.departures[player.index()].is_none()
            && own().any(|row| has_revolt_trigger(row.name()))
            && let Some(index) = actions.iter().position(|action| {
                matches!(action, Action::AnnounceActivate { card, .. }
                    if object(before, *card).is_some_and(|row| {
                        matches!(row.name(), "Renegade Map" | "Implement of Improvement" | "Implement of Ferocity")
                    }))
            })
        {
            return Some(index);
        }
        actions.iter().position(|action| match action {
            Action::ChooseOptional { accept: true } if missing(ENERGY) => before
                .resolving
                .as_ref()
                .and_then(packet_name)
                .is_some_and(energy_attack_trigger),
            Action::Attack { card } if missing(CREW) => object(before, *card).is_some_and(|row| {
                before.crewed_vehicles.iter().any(|crew| {
                    crew.vehicle == row.reference && crew.resolved && !crew.contributors.is_empty()
                })
            }),
            Action::AnnounceCast { card } | Action::Cast { card, .. }
                if before.stack.is_empty() =>
            {
                object(before, *card).is_some_and(|row| match row.name() {
                    "Heart of Kiran" | "Tezzeret the Schemer" | "Ajani Unyielding" => {
                        missing(LOYALTY_CREW)
                    }
                    name if has_revolt_trigger(name) => missing(REVOLT),
                    name if energy_attack_trigger(name) => missing(ENERGY),
                    _ => false,
                })
            }
            _ => false,
        })
    }

    fn record(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        self.record_departures(before, after);
        self.record_payment(coverage, before, after, action);
        self.record_resolution(coverage, before, after, action);
        if matches!(action, Action::FinishAttackers)
            && let Some(crew) = before.crewed_vehicles.iter().find(|crew| {
                crew.resolved
                    && !crew.contributors.is_empty()
                    && after.attackers.contains(&crew.vehicle.card)
                    && exact(after, crew.vehicle).is_some()
            })
        {
            self.note(
                coverage,
                CREW,
                json!({
                    "vehicle": crew.vehicle, "contributors": crew.contributors, "turn": before.turn,
                }),
            );
        }
    }

    fn receipts(&self) -> Option<&[Value]> {
        Some(&self.receipts)
    }
}

#[derive(Deserialize)]
struct DeckSupply {
    basic_land_supply: BasicLandSupply,
}

#[derive(Deserialize)]
struct BasicLandSupply {
    manifest: String,
    cards: Vec<BasicLandIdentity>,
}

#[derive(Deserialize)]
struct BasicLandIdentity {
    name: String,
    oracle_id: String,
}

fn legal_deck_members() -> BTreeMap<String, String> {
    let mut allowed = members(AER, AER_MEMBERS);
    let akh = members(AKH, 272);
    let declared: DeckSupply = serde_json::from_str(DECKS).unwrap();
    let supply = declared.basic_land_supply;
    assert_eq!(supply.manifest, "data/sets/akh.json");
    assert_eq!(supply.cards.len(), BASIC_NAMES.len());
    assert_eq!(
        supply
            .cards
            .iter()
            .map(|row| row.name.as_str())
            .collect::<BTreeSet<_>>(),
        BASIC_NAMES.into_iter().collect::<BTreeSet<_>>()
    );
    for row in supply.cards {
        assert_eq!(akh.get(&row.name), Some(&row.oracle_id));
        let basic = Card::from_name(&row.name).unwrap();
        assert!(basic.is_basic_land());
        assert!(allowed.insert(row.name, row.oracle_id).is_none());
    }
    allowed
}

#[test]
fn aether_revolt_complete_games_exercise_exact_rules_interactions() {
    let allowed = legal_deck_members();
    let workload: Workload = serde_json::from_str(DECKS).unwrap();
    assert_eq!(workload.pairings.len(), 8);
    let mut coverage = WorkloadCoverage::default();
    for pair in 0..workload.pairings.len() {
        run_pair::<AetherRevoltMechanics>("aer", &workload, &allowed, pair, &mut coverage);
    }
    assert_eq!(coverage.games, 32);
    assert_eq!(coverage.cast_colors, 31);
    assert!(coverage.private_branches > 0);
    for event in [REVOLT, ENERGY, IMPROVISE, CREW, LOYALTY_CREW] {
        assert!(
            coverage.events.contains_key(event),
            "AER games did not exercise {event}. Witnessed {:?}",
            coverage.events
        );
    }
}

#[test]
fn every_aether_revolt_identity_is_playable() {
    for (name, oracle) in members(AER, AER_MEMBERS) {
        let card = Card::from_name(&name).unwrap_or_else(|| panic!("missing {name}"));
        assert_eq!(card.info().oracle_id, Some(oracle.as_str()));
        assert!(card.is_supported(), "gated {name}");
    }
}
