//! Causal mechanic receipts from complete Kaladesh constructed games.
use rustmage::*;
use rustmage_core::cards::{ARTIFACT_KIND, CounterKind, Instruction, PlayerCounterKind};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

#[path = "support/complete_games.rs"]
mod complete_games;
use complete_games::*;

const KLD: &str = include_str!("../data/sets/kld.json");
const DECKS: &str = include_str!("../data/decks/kld-set.json");
const KLD_MEMBERS: usize = 264;

const FABRICATE_COUNTERS: &str = "Fabricate put the chosen counters on its exact source";
const FABRICATE_SERVOS: &str = "Fabricate created the chosen cohort of Servo artifact creatures";
const ENERGY: &str = "A resolving removal spell debited the exact chosen energy amount";
const CREW: &str = "A Vehicle attacked after its paid Crew ability resolved";

struct PaidCrew {
    packet: u64,
    turn: u32,
    resolved: bool,
    contributors: Vec<ObjectRef>,
}

#[derive(Default)]
struct KaladeshMechanics {
    events: BTreeSet<&'static str>,
    receipts: Vec<Value>,
    paid_crews: BTreeMap<ObjectRef, PaidCrew>,
}

fn object(view: &Observation, id: CardId) -> Option<&ObjectView> {
    view.objects.iter().find(|row| row.id == id)
}

fn exact(view: &Observation, reference: ObjectRef) -> Option<&ObjectView> {
    object(view, reference.card).filter(|row| row.reference == reference)
}

fn packet_left_resolution(view: &Observation, id: u64) -> bool {
    view.resolving.as_ref().is_none_or(|packet| packet.id != id)
        && view.stack.iter().all(|packet| packet.id != id)
}

fn fabricate_count(name: &str) -> Option<u64> {
    // Each of these deck entries has exactly one triggered ability.
    match name {
        "Glint-Sleeve Artisan"
        | "Highspire Artisan"
        | "Maulfist Squad"
        | "Peema Outrider"
        | "Propeller Pioneer" => Some(1),
        "Weaponcraft Enthusiast" => Some(2),
        _ => None,
    }
}

fn fabricate_source(packet: &SpellView) -> Option<(ObjectRef, &'static str, u64)> {
    if !matches!(packet.kind, StackKind::TriggeredAbility { .. }) || packet.is_copy {
        return None;
    }
    let (source, card) = packet.source_identity()?;
    let name = card.name();
    Some((source, name, fabricate_count(name)?))
}

fn removal_spell(packet: &SpellView) -> bool {
    packet.kind == StackKind::Spell
        && packet
            .source_identity()
            .is_some_and(|(_, card)| matches!(card.name(), "Harnessed Lightning" | "Die Young"))
}

fn energy(view: &Observation, player: Player) -> u64 {
    view.players[player.index()]
        .other_counters
        .iter()
        .find(|counter| counter.kind == PlayerCounterKind::Energy)
        .map_or(0, |counter| counter.count)
}

impl KaladeshMechanics {
    fn note(&mut self, coverage: &mut Coverage, event: &'static str, details: Value) {
        if self.events.insert(event) {
            coverage.note(event);
            self.receipts
                .push(json!({"event": event, "details": details}));
        }
    }

    fn record_fabricate(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        accept: bool,
    ) {
        let Some(packet) = &before.resolving else {
            return;
        };
        let Some((source, name, amount)) = fabricate_source(packet) else {
            return;
        };
        let Some(prior) = exact(before, source).filter(|row| row.zone == Zone::Battlefield) else {
            return;
        };
        if !packet_left_resolution(after, packet.id) {
            return;
        }
        let previous = prior.counters.get(CounterKind::PlusOne);
        let current = exact(after, source)
            .filter(|row| row.zone == Zone::Battlefield)
            .map(|row| row.counters.get(CounterKind::PlusOne));
        let previously_present: BTreeSet<_> =
            before.objects.iter().map(|row| row.reference).collect();
        let servos: Vec<_> = after
            .objects
            .iter()
            .filter(|row| {
                row.zone == Zone::Battlefield
                    && row.controller == packet.controller
                    && row.is_creature()
                    && row.kinds & ARTIFACT_KIND != 0
                    && row.is_token()
                    && row.name() == "Servo Token"
                    && !previously_present.contains(&row.reference)
            })
            .map(|row| row.reference)
            .collect();
        if accept
            && servos.is_empty()
            && previous.checked_add(amount) == current
            && current.is_some()
        {
            self.note(
                coverage,
                FABRICATE_COUNTERS,
                json!({
                    "packet": packet.id, "source": source, "name": name, "amount": amount,
                    "before": previous, "after": current,
                }),
            );
        } else if !accept && current == Some(previous) && servos.len() as u64 == amount {
            self.note(
                coverage,
                FABRICATE_SERVOS,
                json!({
                    "packet": packet.id, "source": source, "name": name, "amount": amount,
                    "servos": servos, "source_counters": previous,
                }),
            );
        }
    }

    fn record_energy(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        amount: u64,
    ) {
        let Some(packet) = before
            .resolving
            .as_ref()
            .filter(|packet| removal_spell(packet))
        else {
            return;
        };
        let Some(choice) = before.player_counter_choice else {
            return;
        };
        let Some((source, definition)) = packet.source_identity() else {
            return;
        };
        let Some(target) = packet.targets.first().and_then(|target| target.object) else {
            return;
        };
        let payer = packet.controller;
        let previous = energy(before, payer);
        let current = energy(after, payer);
        if before.viewer == payer
            && choice.kind == PlayerCounterKind::Energy
            && choice.maximum == previous
            && amount > 0
            && previous.checked_sub(amount) == Some(current)
        {
            self.note(coverage, ENERGY, json!({
                "packet": packet.id, "name": definition.name(), "source": source, "target": target,
                "payer": payer, "amount": amount, "before": previous, "after": current,
            }));
        }
    }

    fn record_crew_payment(&mut self, before: &Observation, after: &Observation) {
        let (Some(choice), Some(proposal)) = (&before.crew_choice, &before.announcing) else {
            return;
        };
        let Some(packet) = after.stack.iter().find(|packet| packet.id == proposal.id) else {
            return;
        };
        let Some(paid) = packet.crew.as_ref() else {
            return;
        };
        if matches!(packet.kind, StackKind::ActivatedAbility { .. })
            && packet
                .source_identity()
                .is_some_and(|(source, _)| source == choice.source)
            && paid
                .paid_power
                .is_some_and(|power| power >= i128::from(choice.minimum))
            && paid.contributors == choice.selected
            && !paid.contributors.is_empty()
            && paid.contributors.iter().all(|&ref_| {
                exact(before, ref_).is_some_and(|row| {
                    row.zone == Zone::Battlefield
                        && row.controller == packet.controller
                        && row.is_creature()
                        && !row.tapped
                }) && exact(after, ref_)
                    .is_some_and(|row| row.zone == Zone::Battlefield && row.tapped)
            })
        {
            self.paid_crews.insert(
                choice.source,
                PaidCrew {
                    packet: packet.id,
                    turn: before.turn,
                    resolved: false,
                    contributors: paid.contributors.clone(),
                },
            );
        }
    }

    fn record_crew_resolution(&mut self, before: &Observation, after: &Observation) {
        let Some(packet) = before.resolving.as_ref().or_else(|| before.stack.last()) else {
            return;
        };
        let Some((source, _)) = packet.source_identity() else {
            return;
        };
        let Some(paid) = self.paid_crews.get_mut(&source) else {
            return;
        };
        if packet.id == paid.packet
            && packet_left_resolution(after, packet.id)
            && exact(before, source)
                .is_some_and(|row| row.zone == Zone::Battlefield && !row.is_creature())
            && exact(after, source)
                .is_some_and(|row| row.zone == Zone::Battlefield && row.is_creature())
            && after
                .crewed_vehicles
                .iter()
                .any(|crew| crew.vehicle == source && crew.resolved)
        {
            paid.resolved = true;
        }
    }

    fn record_crewed_attack(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
    ) {
        for crew in &before.crewed_vehicles {
            let Some(paid) = self.paid_crews.get(&crew.vehicle) else {
                continue;
            };
            if crew.resolved
                && paid.resolved
                && paid.turn == before.turn
                && crew.contributors == paid.contributors
                && after.attackers.contains(&crew.vehicle.card)
                && let Some(vehicle) = exact(after, crew.vehicle)
            {
                self.note(
                    coverage,
                    CREW,
                    json!({
                        "vehicle": crew.vehicle, "name": vehicle.name(), "turn": paid.turn,
                        "packet": paid.packet, "contributors": paid.contributors,
                    }),
                );
                break;
            }
        }
    }
}

impl Mechanics for KaladeshMechanics {
    fn preferred_action(&self, before: &Observation, actions: &[Action]) -> Option<usize> {
        let missing = |event| !self.events.contains(event);
        if before.crew_choice.is_some() {
            return actions
                .iter()
                .position(|action| *action == Action::FinishCrew)
                .or_else(|| {
                    actions
                        .iter()
                        .position(|action| matches!(action, Action::ChooseCrewer { .. }))
                });
        }
        if let Some(packet) = &before.resolving {
            if let Some((_, _, amount)) = fabricate_source(packet)
                && (missing(FABRICATE_COUNTERS) || missing(FABRICATE_SERVOS))
            {
                let accept =
                    missing(FABRICATE_COUNTERS) && (!missing(FABRICATE_SERVOS) || amount == 1);
                return actions
                    .iter()
                    .position(|action| *action == (Action::ChooseOptional { accept }));
            }
            if missing(ENERGY) && removal_spell(packet) && before.player_counter_choice.is_some() {
                let desired = packet
                    .targets
                    .first()
                    .and_then(|target| target.object)
                    .and_then(|target| exact(before, target))
                    .and_then(|row| u64::try_from(row.toughness.saturating_sub(row.damage)).ok())
                    .unwrap_or(1)
                    .max(1);
                return actions
                    .iter()
                    .enumerate()
                    .filter_map(|(index, action)| {
                        let Action::ChoosePlayerCounterAmount { amount } = *action else {
                            return None;
                        };
                        (amount != 0).then_some((index, amount.abs_diff(desired), amount))
                    })
                    .min_by_key(|&(_, distance, amount)| (distance, amount))
                    .map(|(index, _, _)| index);
            }
        }
        if before.announcing.as_ref().is_some_and(removal_spell)
            && let Some(index) = actions.iter().position(|action| {
                matches!(action, Action::ChooseTarget { target: Target::Card(id) }
                    if object(before, *id).is_some_and(|row| row.controller != before.viewer))
            })
        {
            return Some(index);
        }
        let ready_crew = |crew: &ObjectRef| {
            before.crewed_vehicles.iter().any(|history| {
                history.vehicle == *crew
                    && history.resolved
                    && self
                        .paid_crews
                        .get(crew)
                        .is_some_and(|paid| paid.resolved && paid.turn == before.turn)
            })
        };
        if missing(CREW)
            && before.active == before.viewer
            && before.step == Step::BeginCombat
            && before.stack.is_empty()
        {
            if before.crewed_vehicles.iter().any(|history| {
                ready_crew(&history.vehicle)
                    && exact(before, history.vehicle)
                        .is_some_and(|row| row.is_creature() && !row.tapped && !row.summoning_sick)
            }) {
                return actions.iter().position(|action| *action == Action::Pass);
            }
            if let Some(index) = actions.iter().position(|action| {
                matches!(action, Action::AnnounceActivate { card, ability, .. }
                if object(before, *card).is_some_and(|row| {
                    !row.is_creature() && !row.summoning_sick && !row.tapped
                        && row.card.activation(*ability).program.iter()
                            .any(|op| matches!(op, Instruction::Crew { .. }))
                }))
            }) {
                return Some(index);
            }
        }
        actions.iter().position(|action| match action {
            Action::Attack { card } if missing(CREW) => {
                object(before, *card).is_some_and(|row| ready_crew(&row.reference))
            }
            Action::AnnounceCast { card } | Action::Cast { card, .. }
                if before.stack.is_empty() =>
            {
                object(before, *card).is_some_and(|row| match row.name() {
                    "Harnessed Lightning" | "Die Young" => missing(ENERGY),
                    "Renegade Freighter"
                    | "Smuggler's Copter"
                    | "Skysovereign, Consul Flagship" => missing(CREW),
                    name => {
                        fabricate_count(name).is_some()
                            && (missing(FABRICATE_COUNTERS) || missing(FABRICATE_SERVOS))
                    }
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
        if before.turn != after.turn {
            self.paid_crews.clear();
        }
        match *action {
            Action::ChooseOptional { accept } => {
                self.record_fabricate(coverage, before, after, accept)
            }
            Action::ChoosePlayerCounterAmount { amount } => {
                self.record_energy(coverage, before, after, amount)
            }
            Action::FinishCrew => self.record_crew_payment(before, after),
            Action::Pass => self.record_crew_resolution(before, after),
            Action::FinishAttackers => self.record_crewed_attack(coverage, before, after),
            _ => {}
        }
    }

    fn receipts(&self) -> Option<&[Value]> {
        Some(&self.receipts)
    }
}

#[test]
fn kaladesh_complete_games_exercise_exact_rules_interactions() {
    let allowed = members(KLD, KLD_MEMBERS);
    let workload: Workload = serde_json::from_str(DECKS).unwrap();
    assert_eq!(workload.pairings.len(), 8);
    let mut coverage = WorkloadCoverage::default();
    for pair in 0..workload.pairings.len() {
        run_pair::<KaladeshMechanics>("kld", &workload, &allowed, pair, &mut coverage);
    }
    assert_eq!(coverage.games, 32);
    assert_eq!(coverage.cast_colors, 31);
    assert!(coverage.private_branches > 0);
    for event in [FABRICATE_COUNTERS, FABRICATE_SERVOS, ENERGY, CREW] {
        assert!(
            coverage.events.contains_key(event),
            "KLD games did not exercise {event}. Witnessed {:?}",
            coverage.events
        );
    }
}

#[test]
fn every_kaladesh_identity_is_playable() {
    for (name, oracle) in members(KLD, KLD_MEMBERS) {
        let card = Card::from_name(&name).unwrap_or_else(|| panic!("missing {name}"));
        assert_eq!(card.info().oracle_id, Some(oracle.as_str()));
        assert!(card.is_supported(), "gated {name}");
    }
}
