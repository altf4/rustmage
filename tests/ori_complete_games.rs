//! Actual rules outcomes in constructed games using only Magic Origins cards.
use rustmage::*;
use rustmage_core::cards::Effect;
use serde_json::{Value, json};
use std::collections::BTreeSet;

#[path = "support/complete_games.rs"]
mod complete_games;
use complete_games::*;

const ORI: &str = include_str!("../data/sets/ori.json");
const DECKS: &str = include_str!("../data/decks/ori-set.json");
const MEMBERS: usize = 273;

const RENOWN: &str = "A creature dealt player combat damage, became renowned, and gained counters";
const MASTERY: &str =
    "Spell mastery changed an actual resolution with two qualifying graveyard cards";
const WALKER: &str = "A transforming legendary creature returned with its exact planeswalker face";
const SCRY: &str = "A scry chose a destination for a privately seen library card";
const PROWESS: &str = "A resolved prowess trigger increased the source's power and toughness";
const MENACE: &str = "An attacker with menace was blocked by two creatures in one declaration";
const THOPTER: &str = "A printed ability created a flying colorless Thopter artifact creature";

#[derive(Default)]
struct Origins {
    seen: BTreeSet<&'static str>,
    receipts: Vec<Value>,
}

fn find(view: &Observation, id: CardId) -> Option<&ObjectView> {
    view.objects.iter().find(|row| row.id == id)
}

fn renown_amount(name: &str) -> Option<u64> {
    Some(match name {
        "Acolyte of the Inferno"
        | "Akroan Sergeant"
        | "Consul's Lieutenant"
        | "Firefiend Elemental"
        | "Goblin Glory Chaser"
        | "Honored Hierarch"
        | "Kytheon's Irregulars"
        | "Knight of the Pilgrim's Road"
        | "Pharika's Disciple"
        | "Relic Seeker"
        | "Scab-Clan Berserker"
        | "Stalwart Aven"
        | "Topan Freeblade"
        | "Undercity Troll"
        | "War Oracle" => 1,
        "Citadel Castellan" | "Rhox Maulers" | "Valeron Wardens" => 2,
        "Outland Colossus" => 6,
        _ => return None,
    })
}

fn transformed_face(name: &str) -> Option<&'static str> {
    let front = name.split(" // ").next()?;
    Some(match front {
        "Kytheon, Hero of Akros" => "Gideon, Battle-Forged",
        "Jace, Vryn's Prodigy" => "Jace, Telepath Unbound",
        "Liliana, Heretical Healer" => "Liliana, Defiant Necromancer",
        "Chandra, Fire of Kaladesh" => "Chandra, Roaring Flame",
        "Nissa, Vastwood Seer" => "Nissa, Sage Animist",
        _ => return None,
    })
}

fn finished_packet<'a>(
    before: &'a Observation,
    after: &Observation,
    action: &Action,
) -> Option<&'a SpellView> {
    let packet = before.resolving.as_ref().or_else(|| {
        matches!(action, Action::Pass)
            .then(|| before.stack.last())
            .flatten()
    })?;
    (!packet.is_copy
        && after
            .resolving
            .as_ref()
            .is_none_or(|item| item.id != packet.id)
        && after.stack.iter().all(|item| item.id != packet.id))
    .then_some(packet)
}

impl Origins {
    fn note(&mut self, coverage: &mut Coverage, event: &'static str, details: Value) {
        if self.seen.insert(event) {
            coverage.note(event);
            self.receipts
                .push(json!({"event": event, "details": details}));
        }
    }
}

impl Mechanics for Origins {
    fn preferred_action(&self, before: &Observation, actions: &[Action]) -> Option<usize> {
        if self.seen.contains(MENACE) {
            return None;
        }
        actions.iter().position(|action| {
            let Action::Block { attacker, .. } = *action else {
                return false;
            };
            find(before, attacker).is_some_and(|row| row.keywords.contains(Keywords::MENACE))
                && (before.blocks.iter().any(|&(_, target)| target == attacker)
                    || actions
                        .iter()
                        .filter(|action| {
                            matches!(action,
                                Action::Block { attacker: candidate, .. } if *candidate == attacker
                            )
                        })
                        .count()
                        >= 2)
        })
    }

    fn record(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        if let Action::ArrangeLibrary { card, destination } = *action
            && before.library_choice.as_ref().is_some_and(|choice| {
                !choice.surveil && choice.remaining.iter().any(|row| row.id == card)
            })
        {
            self.note(
                coverage,
                SCRY,
                json!({"card": card, "destination": destination}),
            );
        }
        if matches!(action, Action::FinishBlockers) {
            for row in before
                .objects
                .iter()
                .filter(|row| row.attacking && row.keywords.contains(Keywords::MENACE))
            {
                let blockers = before
                    .blocks
                    .iter()
                    .filter(|&&(_, attacker)| attacker == row.id)
                    .count();
                assert!(blockers == 0 || blockers >= 2);
                if blockers >= 2 {
                    self.note(
                        coverage,
                        MENACE,
                        json!({"name": row.name, "attacker": row.reference, "blockers": blockers}),
                    );
                }
            }
        }
        for row in after
            .objects
            .iter()
            .filter(|row| row.zone == Zone::Battlefield)
        {
            let Some(old) = find(before, row.id) else {
                continue;
            };
            if row.renowned
                && !old.renowned
                && row.reference == old.reference
                && renown_amount(row.name)
                    .is_some_and(|amount| row.counters.plus_one >= old.counters.plus_one + amount)
            {
                assert!(row.dealt_combat_damage_this_incarnation);
                self.note(coverage, RENOWN, json!({"name": row.name, "source": row.reference, "counters": row.counters.plus_one}));
            }
            if transformed_face(old.name) == Some(row.name)
                && old.zone == Zone::Battlefield
                && row.reference != old.reference
                && row.card.is_planeswalker()
                && row.counters.loyalty != 0
            {
                assert_eq!(row.owner, old.owner);
                self.note(coverage, WALKER, json!({"front": old.name, "back": row.name, "references": [old.reference, row.reference], "loyalty": row.counters.loyalty}));
            }
        }
        let Some(packet) = finished_packet(before, after, action) else {
            return;
        };
        let Some((source, definition)) = packet.source_identity() else {
            return;
        };
        if packet.cast.is_none()
            && matches!(
                definition.name(),
                "Jhessian Thief" | "Ringwarden Owl" | "Mage-Ring Bully"
            )
            && let (Some(old), Some(new)) = (find(before, source.card), find(after, source.card))
            && old.reference == source
            && new.reference == source
            && (new.power, new.toughness) == (old.power + 1, old.toughness + 1)
        {
            self.note(coverage, PROWESS, json!({"name": definition.name(), "source": source, "power": [old.power, new.power], "toughness": [old.toughness, new.toughness]}));
        }
        let mastery_cards = before
            .objects
            .iter()
            .filter(|row| {
                row.zone == Zone::Graveyard
                    && row.owner == packet.controller
                    && (row.card.is_instant() || row.card.info().type_line.contains("Sorcery"))
            })
            .count();
        if definition.name() == "Necromantic Summons"
            && mastery_cards >= 2
            && let Some(target) = packet.targets.first().and_then(|target| target.object)
            && let Some(row) = find(after, target.card)
            && row.zone == Zone::Battlefield
            && row.reference != target
            && row.counters.plus_one == 2
        {
            self.note(coverage, MASTERY, json!({"spell": definition.name(), "creature": row.reference, "counters": row.counters.plus_one}));
        }
        if definition.name() == "Fiery Impulse"
            && mastery_cards >= 2
            && let Some(target) = packet.targets.first().and_then(|target| target.object)
            && let Some(old) = find(before, target.card)
            && let Some(new) = find(after, target.card)
            && (new.reference == old.reference && new.damage == old.damage + 3
                || new.zone == Zone::Graveyard && old.toughness - old.damage == 3)
        {
            self.note(
                coverage,
                MASTERY,
                json!({"spell": definition.name(), "creature": target, "damage": 3}),
            );
        }
        if matches!(
            definition.name(),
            "Ghirapur Gearcrafter"
                | "Pia and Kiran Nalaar"
                | "Thopter Engineer"
                | "Whirler Rogue"
                | "Hangarback Walker"
        ) {
            let thopters: Vec<_> = after
                .objects
                .iter()
                .filter(|row| {
                    row.zone == Zone::Battlefield
                        && row.controller == packet.controller
                        && row.is_token()
                        && row.has_subtype("Thopter")
                        && find(before, row.id).is_none_or(|old| old.reference != row.reference)
                })
                .collect();
            if !thopters.is_empty() {
                for row in &thopters {
                    assert_eq!(row.colors, 0);
                    assert!(row.keywords.contains(Keywords::FLYING));
                    assert!(row.card.is_artifact());
                    assert!(matches!(row.card.effect(), Effect::Creature(1, 1)));
                }
                self.note(coverage, THOPTER, json!({"source": source, "name": definition.name(), "tokens": thopters.iter().map(|row| row.reference).collect::<Vec<_>>()}));
            }
        }
    }

    fn receipts(&self) -> Option<&[Value]> {
        Some(&self.receipts)
    }
}

#[test]
fn magic_origins_complete_games_exercise_its_mechanics() {
    let allowed = members(ORI, MEMBERS);
    let workload: Workload = serde_json::from_str(DECKS).unwrap();
    assert_eq!(workload.pairings.len(), 8);
    let mut coverage = WorkloadCoverage::default();
    for pair in 0..workload.pairings.len() {
        run_pair::<Origins>("ori", &workload, &allowed, pair, &mut coverage);
    }
    assert_eq!(coverage.games, 32);
    assert_eq!(coverage.cast_colors, 31);
    assert!(coverage.private_branches > 0);
    for event in [RENOWN, MASTERY, WALKER, SCRY, PROWESS, MENACE, THOPTER] {
        assert!(
            coverage.events.contains_key(event),
            "missing {event}: {:?}",
            coverage.events
        );
    }
}

#[test]
fn every_magic_origins_identity_is_supported() {
    for (name, oracle) in members(ORI, MEMBERS) {
        let card = Card::from_name(&name).unwrap_or_else(|| panic!("missing {name}"));
        assert!(card.is_supported(), "gated {name}");
        assert_eq!(card.info().oracle_id, Some(oracle.as_str()), "{name}");
    }
}
