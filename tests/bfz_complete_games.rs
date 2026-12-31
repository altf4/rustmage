//! Rules outcomes in complete constructed games using only Battle for Zendikar cards.
use rustmage::*;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

#[path = "support/complete_games.rs"]
mod complete_games;
use complete_games::*;

const BFZ: &str = include_str!("../data/sets/bfz.json");
const DECKS: &str = include_str!("../data/decks/bfz-set.json");
const BFZ_MEMBERS: usize = 254;

const AWAKEN: &str = "An alternative cost animated an exact controlled land with counters";
const INGEST: &str = "Ingest exiled a card belonging to the player dealt combat damage";
const PROCESS: &str = "A Processor moved a previously ingested card to its owner's graveyard";
const RALLY: &str = "Rally granted a new combat keyword to a controlled creature";
const LANDFALL: &str = "Landfall raised the power of the source creature";
const CONVERGE: &str = "Two or more different paid colors became counters on the entrant";
const SCION: &str = "A spell or ability made a colorless 1/1 Eldrazi Scion";
const DEVOID: &str = "A colored payment cast a devoid card that entered colorless";

#[derive(Default)]
struct Zendikar {
    seen: BTreeSet<&'static str>,
    ingested: BTreeMap<ObjectRef, ObjectRef>,
    receipts: Vec<Value>,
}

fn object(view: &Observation, id: CardId) -> Option<&ObjectView> {
    view.objects.iter().find(|row| row.id == id)
}

fn exact(view: &Observation, reference: ObjectRef) -> Option<&ObjectView> {
    object(view, reference.card).filter(|row| row.reference == reference)
}

fn resolved<'a>(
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

fn ingest(name: &str) -> bool {
    matches!(
        name,
        "Benthic Infiltrator"
            | "Culling Drone"
            | "Dominator Drone"
            | "Fathom Feeder"
            | "Salvage Drone"
            | "Sludge Crawler"
            | "Vile Aggregate"
    )
}

fn rally(name: &str) -> Option<Keywords> {
    Some(match name {
        "Firemantle Mage" => Keywords::MENACE,
        "Kor Bladewhirl" => Keywords::FIRST_STRIKE,
        "Lantern Scout" => Keywords::LIFELINK,
        "Makindi Patrol" => Keywords::VIGILANCE,
        "Chasm Guide" => Keywords::HASTE,
        "Resolute Blademaster" => Keywords::DOUBLE_STRIKE,
        _ => return None,
    })
}

fn awaken_counters(name: &str) -> Option<u64> {
    Some(match name {
        "Clutch of Currents" | "Rush of Ice" | "Sheer Drop" => 3,
        "Coastal Discovery" | "Earthen Arms" | "Planar Outburst" | "Roil Spout" => 4,
        _ => return None,
    })
}

fn landfall_bonus(name: &str) -> Option<(i128, i128)> {
    Some(match name {
        "Scythe Leopard" | "Snapping Gnarlid" => (1, 1),
        "Makindi Sliderunner" => (1, 0),
        "Valakut Predator" | "Territorial Baloth" => (2, 2),
        _ => return None,
    })
}

fn scion_count(name: &str) -> Option<usize> {
    Some(match name {
        "Blisterpod" | "Carrier Thrall" => 1,
        "Call the Scions" | "Eyeless Watcher" => 2,
        "Brood Monitor" | "Spawning Bed" => 3,
        _ => return None,
    })
}

impl Zendikar {
    fn note(&mut self, coverage: &mut Coverage, event: &'static str, details: Value) {
        if self.seen.insert(event) {
            coverage.note(event);
            self.receipts
                .push(json!({ "event": event, "details": details }));
        }
    }

    fn record_cast(
        &mut self,
        coverage: &mut Coverage,
        packet: &SpellView,
        before: &Observation,
        after: &Observation,
    ) {
        let (Some((source, card)), Some(cast)) = (packet.source_identity(), packet.cast) else {
            return;
        };
        if let Some(amount) = awaken_counters(card.name())
            && let Some(spec) = card.awaken()
            && cast.printed_mana_alternative == Some(spec.mana)
            && let Some(bound) = packet.targets.iter().max_by_key(|target| target.group)
            && let Some(land) = bound.object
            && let (Some(old), Some(new)) = (exact(before, land), exact(after, land))
            && old.zone == Zone::Battlefield
            && old.controller == cast.caster
            && old.kinds & PermanentType::Land.mask() != 0
            && !old.is_creature()
            && new.zone == Zone::Battlefield
            && new.controller == cast.caster
            && new.is_creature()
            && new.kinds & PermanentType::Land.mask() != 0
            && new.has_subtype("Elemental")
            && new.keywords.contains(Keywords::HASTE)
        {
            let old_counters = old.counters.get(CounterKind::PlusOne);
            let new_counters = new.counters.get(CounterKind::PlusOne);
            let earthen_arms_bonus = card.name() == "Earthen Arms"
                && packet
                    .targets
                    .iter()
                    .any(|target| target.group == 0 && target.object == Some(land));
            assert_eq!(
                new_counters,
                old_counters + amount + 2 * u64::from(earthen_arms_bonus)
            );
            self.note(
                coverage,
                AWAKEN,
                json!({
                    "spell": packet.id, "name": card.name(), "land": land,
                    "counter_change": [old_counters, new_counters], "payment": cast.payment,
                }),
            );
        }
        let Some(entrant) = object(after, source.card).filter(|row| {
            row.zone == Zone::Battlefield
                && row.reference != source
                && row.card == card
                && row.controller == cast.caster
                && row.entered_from_cast_spell
        }) else {
            return;
        };
        let colors = cast.payment[..5]
            .iter()
            .filter(|&&spent| spent != 0)
            .count() as u64;
        if matches!(
            card.name(),
            "Tajuru Stalwart" | "Woodland Wanderer" | "Skyrider Elf"
        ) && colors >= 2
        {
            assert_eq!(entrant.counters.get(CounterKind::PlusOne), colors);
            self.note(
                coverage,
                CONVERGE,
                json!({
                    "spell": packet.id, "name": card.name(), "payment": cast.payment,
                    "entrant": entrant.reference, "counters": colors,
                }),
            );
        }
        if card.has_devoid()
            && colors > 0
            && let Some(spell) = exact(before, source).filter(|row| row.zone == Zone::Stack)
        {
            assert_eq!((spell.colors, entrant.colors), (0, 0));
            self.note(
                coverage,
                DEVOID,
                json!({
                    "spell": packet.id, "name": card.name(), "payment": cast.payment,
                    "entrant": entrant.reference,
                }),
            );
        }
    }
}

impl Mechanics for Zendikar {
    fn preferred_action(&self, before: &Observation, actions: &[Action]) -> Option<usize> {
        if !self.seen.contains(PROCESS)
            && let Some(index) = actions.iter().position(|action| {
                matches!(action, Action::ProcessExiledCard { object }
                    if self.ingested.contains_key(object))
            })
        {
            return Some(index);
        }
        if before.decision == "priority" && before.stack.is_empty() && !self.seen.contains(AWAKEN) {
            return actions.iter().position(|action| {
                matches!(action, Action::AnnouncePrintedManaAlternative { object: source, .. }
                    if exact(before, *source).is_some_and(|row| row.card.awaken().is_some()))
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
        if matches!(
            action,
            Action::ProcessExiledCard { .. } | Action::ProcessExiledPile { .. }
        ) && let Some((old, new, ingest_source)) = after.objects.iter().find_map(|new| {
            let old = object(before, new.id)?;
            let ingest_source = self.ingested.get(&old.reference).copied()?;
            (new.zone == Zone::Graveyard
                && old.zone == Zone::Exile
                && old.owner == new.owner
                && old.reference != new.reference)
                .then_some((old, new, ingest_source))
        }) {
            self.note(
                coverage,
                PROCESS,
                json!({
                    "ingest_source": ingest_source, "exiled_card": old.reference,
                    "graveyard_card": new.reference, "owner": new.owner,
                }),
            );
        }
        let Some(packet) = resolved(before, after, action) else {
            return;
        };
        let Some((source, card)) = packet.source_identity() else {
            return;
        };
        if packet.cast.is_some() {
            self.record_cast(coverage, packet, before, after);
        } else {
            if ingest(card.name())
                && let Some(damage) = packet.damage_event
                && damage.combat
                && damage.amount > 0
                && damage.dealer == Some(source)
                && before.players[damage.player.index()]
                    .library_count
                    .checked_sub(1)
                    == Some(after.players[damage.player.index()].library_count)
            {
                for row in after.objects.iter().filter(|row| {
                    row.zone == Zone::Exile
                        && row.owner == damage.player
                        && exact(before, row.reference).is_none()
                }) {
                    self.ingested.insert(row.reference, source);
                    self.note(
                        coverage,
                        INGEST,
                        json!({
                            "source": source, "name": card.name(), "exiled": row.reference,
                            "victim": damage.player, "combat_damage": damage.amount,
                        }),
                    );
                }
            }
            if let Some(keyword) = rally(card.name())
                && let Some(ally) = packet
                    .entering_object
                    .and_then(|entrant| exact(before, entrant))
                && ally.controller == packet.controller
                && ally.has_subtype("Ally")
                && let Some(old) = before.objects.iter().find(|row| {
                    row.zone == Zone::Battlefield
                        && row.controller == packet.controller
                        && row.is_creature()
                        && !row.keywords.contains(keyword)
                        && exact(after, row.reference)
                            .is_some_and(|new| new.keywords.contains(keyword))
                })
            {
                self.note(
                    coverage,
                    RALLY,
                    json!({"source": source, "name": card.name(), "ally": ally.reference, "recipient": old.reference}),
                );
            }
            if let Some((power, toughness)) = landfall_bonus(card.name())
                && let Some(land) = packet
                    .entering_object
                    .and_then(|entrant| exact(before, entrant))
                && land.controller == packet.controller
                && land.kinds & PermanentType::Land.mask() != 0
                && let (Some(old), Some(new)) = (exact(before, source), exact(after, source))
                && (new.power, new.toughness) == (old.power + power, old.toughness + toughness)
            {
                self.note(
                    coverage,
                    LANDFALL,
                    json!({"source": source, "name": card.name(), "land": land.reference, "power": [old.power, new.power]}),
                );
            }
        }
        if let Some(expected) = scion_count(card.name()) {
            let scions: Vec<_> = after
                .objects
                .iter()
                .filter(|row| {
                    row.zone == Zone::Battlefield
                        && row.is_token()
                        && row.controller == packet.controller
                        && row.has_subtype("Eldrazi")
                        && row.has_subtype("Scion")
                        && exact(before, row.reference).is_none()
                })
                .map(|row| {
                    assert_eq!(row.colors, 0);
                    assert_eq!((row.power, row.toughness), (1, 1));
                    row.reference
                })
                .collect();
            if scions.is_empty() {
                return;
            }
            assert_eq!(scions.len(), expected);
            self.note(
                coverage,
                SCION,
                json!({"source": source, "name": card.name(), "tokens": scions}),
            );
        }
    }

    fn receipts(&self) -> Option<&[Value]> {
        Some(&self.receipts)
    }
}

#[test]
fn battle_for_zendikar_complete_games_exercise_its_mechanics() {
    let allowed = members(BFZ, BFZ_MEMBERS);
    let workload: Workload = serde_json::from_str(DECKS).unwrap();
    assert_eq!(workload.pairings.len(), 8);
    let mut coverage = WorkloadCoverage::default();
    for pair in 0..workload.pairings.len() {
        run_pair::<Zendikar>("bfz", &workload, &allowed, pair, &mut coverage);
    }
    assert_eq!(coverage.games, 32);
    assert_eq!(coverage.cast_colors, 31);
    assert!(coverage.private_branches > 0);
    for event in [
        AWAKEN, INGEST, PROCESS, RALLY, LANDFALL, CONVERGE, SCION, DEVOID,
    ] {
        assert!(
            coverage.events.contains_key(event),
            "missing {event}: {:?}",
            coverage.events
        );
    }
}

#[test]
fn every_battle_for_zendikar_identity_is_supported() {
    for (name, oracle) in members(BFZ, BFZ_MEMBERS) {
        let card = Card::from_name(&name).unwrap_or_else(|| panic!("missing {name}"));
        assert!(card.is_supported(), "gated {name}");
        assert_eq!(card.info().oracle_id, Some(oracle.as_str()));
        assert_eq!(card.name(), name);
    }
}
