//! Constructed games using only the physical Dominaria United card pool.
use rustmage::*;
use serde_json::{Value, json};

#[path = "support/complete_games.rs"]
mod complete_games;
use complete_games::*;

const KICKER: &str = "Paid kicker";
const ENLIST: &str = "Enlisted a contributor";
const READ_AHEAD: &str = "Chose a Read Ahead chapter";
const DOMAIN: &str = "Entered with a Domain base value above one";
const POWERSTONE: &str = "Created a tapped Powerstone";
const COPIED: &str = "Copied a spell";

#[derive(Default)]
struct DmuMechanics {
    receipts: Vec<Value>,
}

impl DmuMechanics {
    fn note(&mut self, coverage: &mut Coverage, event: &'static str, details: Value) {
        coverage.note(event);
        self.receipts
            .push(json!({ "event": event, "details": details }));
    }
}

impl Mechanics for DmuMechanics {
    fn preferred_action(&self, observation: &Observation, actions: &[Action]) -> Option<usize> {
        if observation.step == Step::Attackers {
            let has_enlist = |card: CardId| {
                observation.objects.iter().any(|object| {
                    object.id == card && object.card.info().oracle_keywords.contains(&"Enlist")
                })
            };
            let can_attack = |action: &Action| match action {
                Action::Attack { card } => Some(*card),
                _ => None,
            };
            let mut available = actions.iter().filter_map(can_attack);
            // Leave a second legal attacker untapped as a potential contributor.
            if observation.attackers.iter().copied().any(has_enlist) && available.next().is_some() {
                return actions
                    .iter()
                    .position(|action| *action == Action::FinishAttackers);
            }
            if actions.iter().filter_map(can_attack).take(2).count() == 2
                && let Some(index) = actions
                    .iter()
                    .position(|action| can_attack(action).is_some_and(has_enlist))
            {
                return Some(index);
            }
        }

        // Exercise Karn's +1 even when the ordinary smoke policy prefers another ability.
        actions.iter().position(|action| {
            matches!(
                action,
                Action::AnnounceActivate { card, ability: 0, .. }
                    | Action::BeginActivate { card, ability: 0, .. }
                    | Action::Activate { card, ability: 0, .. }
                    if observation.objects.iter().any(|object| {
                        object.id == *card && object.name == "Karn, Living Legacy"
                    })
            )
        })
    }

    fn record(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        if let Action::ChooseEnlist {
            contributor: Some(contributor),
        } = action
            && let Some(choice) = before.enlist_choice.as_ref()
        {
            self.note(
                coverage,
                ENLIST,
                json!({
                    "attacker": choice.attacker, "contributor": contributor
                }),
            );
        }
        if let Action::ChooseEntryValue {
            value: EntryChoiceValue::Number(chapter),
        } = action
            && let Some(choice) = before.entry_value.as_ref()
            && choice.card.has_subtype("Saga")
        {
            self.note(
                coverage,
                READ_AHEAD,
                json!({
                    "card": choice.card.name(), "chapter": chapter, "object": choice.object
                }),
            );
        }
        for spell in &after.stack {
            if spell.kind != StackKind::Spell || before.stack.iter().any(|old| old.id == spell.id) {
                continue;
            }
            if spell.is_copy {
                self.note(coverage, COPIED, json!({"spell": spell.id}));
            } else if let Some(cast) = spell.cast
                && cast.kicker == Some(true)
                && let Some((_, card)) = spell.source_identity()
            {
                self.note(
                    coverage,
                    KICKER,
                    json!({
                        "card": card.name(), "payment": cast.payment, "slots": cast.kicker_slots
                    }),
                );
            }
        }
        for object in after
            .objects
            .iter()
            .filter(|object| object.zone == Zone::Battlefield)
        {
            if before
                .objects
                .iter()
                .any(|old| old.reference == object.reference && old.zone == Zone::Battlefield)
            {
                continue;
            }
            if object.is_token() && object.has_subtype("Powerstone") && object.tapped {
                self.note(coverage, POWERSTONE, json!({"object": object.reference}));
            }
            if object.name == "Nishoba Brawler" && object.power >= 2 {
                self.note(
                    coverage,
                    DOMAIN,
                    json!({
                        "object": object.reference, "power": object.power
                    }),
                );
            }
        }
    }

    fn receipts(&self) -> Option<&[Value]> {
        Some(&self.receipts)
    }
}

#[test]
fn dmu_constructed_games_exercise_all_five_colors_and_set_mechanics() {
    let set = members(include_str!("../data/sets/dmu.json"), 271);
    let workload: Workload =
        serde_json::from_str(include_str!("../data/decks/dmu-set-only.json")).unwrap();
    let mut coverage = WorkloadCoverage::default();
    for pair in 0..workload.pairings.len() {
        run_pair::<DmuMechanics>("dmu", &workload, &set, pair, &mut coverage);
    }
    assert_eq!(coverage.games, 20);
    assert_eq!(coverage.cast_colors, 31);
    assert!(coverage.private_branches > 0);
    for event in [KICKER, ENLIST, READ_AHEAD, DOMAIN, POWERSTONE, COPIED] {
        assert!(
            coverage.events.contains_key(event),
            "DMU games did not exercise {event}"
        );
    }
}

#[test]
fn dmu_members_share_the_pinned_physical_identities_and_are_supported() {
    for (name, oracle_id) in members(include_str!("../data/sets/dmu.json"), 271) {
        let card = Card::from_name(&name).unwrap();
        assert_eq!(card.info().oracle_id, Some(oracle_id.as_str()));
        assert!(card.is_supported(), "gated {name}");
    }
}
