//! Natural Constructed games using only physical Phyrexia: All Will Be One cards.
use rustmage::*;
use serde_json::{Value, json};
use std::collections::BTreeMap;

#[path = "support/complete_games.rs"]
mod complete_games;
use complete_games::*;

const TOXIC: &str = "Toxic dealt combat poison";
const OIL_ADDED: &str = "Oil counters added";
const OIL_REMOVED: &str = "Oil counters removed from a surviving permanent";
const PROLIFERATED: &str = "Proliferated";
const PROLIFERATED_OIL: &str = "Proliferate increased oil";
const PROLIFERATED_POISON: &str = "Proliferate increased poison";
const CORRUPTED: &str = "Corrupted effect applied";
const MIRRODIN: &str = "For Mirrodin entered and attached its Rebel";
const PHYREXIAN_LIFE: &str = "Life paid for a Phyrexian spell symbol";
const COMPLEATED: &str = "Life-paid planeswalker entered with reduced loyalty";

const MAJOR_WALKERS: [&str; 3] = [
    "Jace, the Perfected Mind",
    "Nissa, Ascended Animist",
    "Vraska, Betrayal's Sting",
];
const EQUIPMENT: [&str; 4] = [
    "Barbed Batterfist",
    "Goldwarden's Helm",
    "Hexgold Halberd",
    "Vulshok Splitter",
];

struct PaidCast {
    card: Card,
    controller: Player,
    stack_id: u64,
    life: u16,
}

struct Proliferation {
    player: Player,
    permanents: Vec<(ObjectRef, u64)>,
    players: Vec<(Player, u64)>,
}

#[derive(Default)]
struct OneMechanics {
    receipts: Vec<Value>,
    completing: BTreeMap<ObjectRef, PaidCast>,
    proliferation: Option<Proliferation>,
}

fn exact_battlefield(view: &Observation, exact: ObjectRef) -> Option<&ObjectView> {
    view.objects
        .iter()
        .find(|object| object.reference == exact && object.zone == Zone::Battlefield)
}

fn poison(view: &Observation, player: Player) -> u64 {
    view.players[player.index()].poison_counters
}

impl OneMechanics {
    fn note(&mut self, coverage: &mut Coverage, event: &'static str, details: Value) {
        coverage.note(event);
        self.receipts
            .push(json!({ "mechanic": event, "details": details }));
    }

    fn record_toxic(&mut self, coverage: &mut Coverage, before: &Observation, after: &Observation) {
        for hit in &after.combat_damaged_players {
            if before.combat_damaged_players.contains(hit) {
                continue;
            }
            let Some(source) = exact_battlefield(before, hit.source)
                .or_else(|| exact_battlefield(after, hit.source))
                .filter(|source| source.toxic > 0)
            else {
                continue;
            };
            let (old, new) = (poison(before, hit.player), poison(after, hit.player));
            if new > old {
                self.note(
                    coverage,
                    TOXIC,
                    json!({
                        "source": source.reference,
                        "name": source.name,
                        "toxic": source.toxic,
                        "recipient": hit.player,
                        "poison_before": old,
                        "poison_after": new,
                    }),
                );
            }
        }
    }

    fn record_casts(&mut self, coverage: &mut Coverage, before: &Observation, after: &Observation) {
        for item in &after.stack {
            if item.kind != StackKind::Spell
                || item.is_copy
                || before.stack.iter().any(|prior| prior.id == item.id)
            {
                continue;
            }
            let (Some((source, card)), Some(cast)) = (item.source_identity(), item.cast) else {
                continue;
            };
            let opponent_poison = poison(after, cast.caster.other());
            if opponent_poison >= 3
                && (card.name() == "Viral Spawning" && cast.method == CastMethod::Flashback
                    || card.name() == "Distorted Curiosity" && cast.payment == [0, 1, 0, 0, 0, 0])
            {
                self.note(
                    coverage,
                    CORRUPTED,
                    json!({
                        "card": card.name(),
                        "source": source,
                        "opponent_poison": opponent_poison,
                        "cast_method": cast.method,
                        "payment": cast.payment,
                    }),
                );
            }
            if cast.phyrexian_life == 0 {
                continue;
            }
            self.note(
                coverage,
                PHYREXIAN_LIFE,
                json!({
                    "card": card.name(),
                    "source": source,
                    "stack_id": item.id,
                    "caster": cast.caster,
                    "life_paid": cast.phyrexian_life,
                    "mana_paid": cast.payment,
                }),
            );
            if MAJOR_WALKERS.contains(&card.name()) {
                self.completing.insert(
                    source,
                    PaidCast {
                        card,
                        controller: cast.caster,
                        stack_id: item.id,
                        life: cast.phyrexian_life,
                    },
                );
            }
        }
    }

    fn record_entry_and_oil(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
    ) {
        for object in after
            .objects
            .iter()
            .filter(|object| object.zone == Zone::Battlefield)
        {
            let old = exact_battlefield(before, object.reference);
            let old_oil = old.map_or(0, |object| object.counters.get(CounterKind::Oil));
            let oil = object.counters.get(CounterKind::Oil);
            if old_oil != oil {
                self.note(
                    coverage,
                    if oil > old_oil {
                        OIL_ADDED
                    } else {
                        OIL_REMOVED
                    },
                    json!({
                        "object": object.reference,
                        "card": object.name,
                        "oil_before": old_oil,
                        "oil_after": oil,
                    }),
                );
            }

            let opponent_poison = poison(after, object.controller.other());
            let reward = Keywords::DEATHTOUCH.union(Keywords::LIFELINK);
            if object.name == "Bonepicker Skirge"
                && opponent_poison >= 3
                && object.keywords.contains(reward)
                && !old.is_some_and(|prior| prior.keywords.contains(reward))
            {
                self.note(
                    coverage,
                    CORRUPTED,
                    json!({
                        "card": object.name,
                        "source": object.reference,
                        "opponent_poison": opponent_poison,
                        "gained": ["deathtouch", "lifelink"],
                    }),
                );
            }

            if old.is_some() {
                continue;
            }
            if object.is_token()
                && object.has_subtype("Rebel")
                && let Some(equipment) = after.objects.iter().find(|candidate| {
                    candidate.zone == Zone::Battlefield
                        && candidate.attached_to == Some(object.reference)
                        && candidate.has_subtype("Equipment")
                        && EQUIPMENT.contains(&candidate.name)
                })
            {
                self.note(
                    coverage,
                    MIRRODIN,
                    json!({
                        "equipment": equipment.reference,
                        "card": equipment.name,
                        "rebel": object.reference,
                        "controller": object.controller,
                    }),
                );
            }

            if self.completing.is_empty() {
                continue;
            }
            let Some(stack_generation) = object.reference.generation.checked_sub(1) else {
                continue;
            };
            let source = ObjectRef {
                generation: stack_generation,
                ..object.reference
            };
            if let Some(cast) = self.completing.remove(&source) {
                assert_eq!(object.card, cast.card);
                assert_eq!(object.controller, cast.controller);
                let starting = cast.card.starting_loyalty();
                let loyalty = object.counters.get(CounterKind::Loyalty);
                assert_eq!(
                    loyalty,
                    starting.saturating_sub(u64::from(cast.life)),
                    "{} loyalty after paying {} life for stack item {}",
                    cast.card.name(),
                    cast.life,
                    cast.stack_id,
                );
                self.note(
                    coverage,
                    COMPLEATED,
                    json!({
                        "card": cast.card.name(),
                        "stack_id": cast.stack_id,
                        "entrant": object.reference,
                        "caster": cast.controller,
                        "life_paid": cast.life,
                        "printed_loyalty": starting,
                        "entry_loyalty": loyalty,
                    }),
                );
            }
        }
        self.completing.retain(|_, cast| {
            after.stack.iter().any(|item| item.id == cast.stack_id)
                || after
                    .resolving
                    .as_ref()
                    .is_some_and(|item| item.id == cast.stack_id)
                || after.decision == "replacement"
        });
    }

    fn record_proliferate(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        if matches!(action, Action::FinishProliferate) {
            let view = before
                .proliferate_choice
                .as_ref()
                .expect("proliferate choices");
            assert!(
                self.proliferation.is_none(),
                "previous proliferation still pending"
            );
            self.proliferation = Some(Proliferation {
                player: view.player,
                permanents: view
                    .selected_permanents
                    .iter()
                    .map(|&target| {
                        let old =
                            exact_battlefield(before, target).expect("public existing target");
                        (target, old.counters.get(CounterKind::Oil))
                    })
                    .collect(),
                players: view
                    .selected_players
                    .iter()
                    .map(|&player| (player, poison(before, player)))
                    .collect(),
            });
        }
        if after.decision == "replacement" {
            return;
        }
        let Some(completed) = self.proliferation.take() else {
            return;
        };
        self.note(coverage, PROLIFERATED, json!({
            "chooser": completed.player,
            "selected_permanents": completed.permanents.iter().map(|&(object, _)| object).collect::<Vec<_>>(),
            "selected_players": completed.players.iter().map(|&(player, _)| player).collect::<Vec<_>>(),
        }));
        for (object, old) in completed.permanents {
            if let Some(permanent) = exact_battlefield(after, object) {
                let new = permanent.counters.get(CounterKind::Oil);
                if new > old {
                    self.note(
                        coverage,
                        PROLIFERATED_OIL,
                        json!({
                            "chooser": completed.player,
                            "object": object,
                            "card": permanent.name,
                            "oil_before": old,
                            "oil_after": new,
                        }),
                    );
                }
            }
        }
        for (recipient, old) in completed.players {
            let new = poison(after, recipient);
            if new > old {
                self.note(
                    coverage,
                    PROLIFERATED_POISON,
                    json!({
                        "chooser": completed.player,
                        "recipient": recipient,
                        "poison_before": old,
                        "poison_after": new,
                    }),
                );
            }
        }
    }
}

impl Mechanics for OneMechanics {
    fn record(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        self.record_toxic(coverage, before, after);
        self.record_casts(coverage, before, after);
        self.record_entry_and_oil(coverage, before, after);
        self.record_proliferate(coverage, before, after, action);
    }

    fn receipts(&self) -> Option<&[Value]> {
        Some(&self.receipts)
    }
}

fn members() -> BTreeMap<String, String> {
    complete_games::members(include_str!("../data/sets/one.json"), 271)
}

#[test]
fn one_complete_games_exercise_all_colors_and_set_mechanics() {
    let workload: Workload =
        serde_json::from_str(include_str!("../data/decks/one-set-only.json")).unwrap();
    assert_eq!(workload.pairings.len(), 5);
    let members = members();
    let mut coverage = WorkloadCoverage::default();
    for (pair_index, pairing) in workload.pairings.iter().enumerate() {
        assert_eq!(pairing.runs.len(), 4);
        assert!(
            pairing
                .runs
                .iter()
                .all(|run| run.seed == pairing.runs[0].seed)
        );
        assert_eq!(
            pairing
                .runs
                .iter()
                .map(|run| (run.swap_decks, run.starting_player))
                .collect::<Vec<_>>(),
            [(false, 0), (false, 1), (true, 0), (true, 1)]
        );
        run_pair::<OneMechanics>("one", &workload, &members, pair_index, &mut coverage);
    }
    assert_eq!(coverage.games, 20);
    assert_eq!(coverage.cast_colors, 31, "colors from actual spell casts");
    assert!(coverage.private_branches > 0);
    for mechanic in [
        TOXIC,
        OIL_ADDED,
        OIL_REMOVED,
        PROLIFERATED,
        PROLIFERATED_OIL,
        PROLIFERATED_POISON,
        CORRUPTED,
        MIRRODIN,
        PHYREXIAN_LIFE,
        COMPLEATED,
    ] {
        assert!(
            coverage.events.contains_key(mechanic),
            "ONE games did not exercise {mechanic}"
        );
    }
}

#[test]
fn one_all_271_physical_identities_are_supported() {
    for (name, identity) in members() {
        let card = Card::from_name(&name).unwrap_or_else(|| panic!("missing {name}"));
        assert!(card.is_supported(), "gated {name}");
        assert_eq!(card.info().oracle_id, Some(identity.as_str()));
    }
}
