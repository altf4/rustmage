//! Twenty-four constructed M20-only games, with two seat orders per seeded deal.
//! The shared runner bounds each game at 4,096 decisions and records gameplay
//! and replay times separately. Full fork verification is available through
//! RUSTMAGE_VERIFY_ALL_FORKS. Focused rules tests cover individual card obligations.
use rustmage::*;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

#[path = "support/complete_games.rs"]
mod complete_games;
use complete_games::*;

const SET: &str = include_str!("../data/sets/m20.json");
const DECKS: &str = include_str!("../data/decks/m20-set-only.json");
const MEMBER_COUNT: usize = 329;

const REEF_LAND: &str = "Risen Reef put a looked-at land onto the battlefield tapped";
const REEF_HAND: &str = "Risen Reef put a privately looked-at card into hand";
const WOODLAND_BATCH: &str = "Woodland Champion gained counters for multiple simultaneous tokens";
const LEYLINE: &str = "Leyline of Abundance began on the battlefield";
const VANGUARD: &str = "Skyknight Vanguard created a tapped and attacking Soldier";
const PAIRED_TOP: &str = "Scheming Symmetry completed two private top-library searches";
const AERIALIST: &str = "Bloodthirsty Aerialist put a counter on itself after life gain";
const BLOOD_FOR_BONES: &str = "Blood for Bones returned an exact creature card from the graveyard";
const SPITFIRE: &str = "Chandra's Spitfire gained power after opposing noncombat damage";
const VEIL: &str = "Veil of Summer granted hexproof from blue and black";

#[derive(Default)]
struct M20Mechanics {
    receipts: Vec<Value>,
    first_search: BTreeMap<u64, (Player, ObjectRef)>,
}

fn object(view: &Observation, id: CardId) -> Option<&ObjectView> {
    view.objects.iter().find(|object| object.id == id)
}

fn permanent(view: &Observation, reference: ObjectRef) -> Option<&ObjectView> {
    object(view, reference.card)
        .filter(|object| object.reference == reference && object.zone == Zone::Battlefield)
}

fn entered(view: &Observation, old: ObjectRef) -> Option<&ObjectView> {
    object(view, old.card)
        .filter(|object| object.reference != old && object.zone == Zone::Battlefield)
}

fn live_packet(view: &Observation, id: u64) -> bool {
    view.stack
        .iter()
        .chain(view.resolving.as_ref())
        .any(|item| item.id == id)
}

impl M20Mechanics {
    fn note(&mut self, coverage: &mut Coverage, event: &'static str, details: Value) {
        coverage.note(event);
        self.receipts
            .push(json!({ "event": event, "details": details }));
    }

    fn record_reef(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        packet: &SpellView,
    ) {
        let look = before
            .library_selection
            .as_ref()
            .expect("Reef private look");
        assert!(!look.public && !look.reveal);
        let player = packet.controller;
        let old = &before.players[player.index()];
        let new = &after.players[player.index()];
        assert_eq!(before.viewer, player);
        assert_eq!(old.library_count, new.library_count + 1);

        if let Some(land) = look.selected.first() {
            let permanent = entered(after, land.reference).expect("selected Reef land entered");
            assert_eq!(permanent.card, land.card);
            assert_eq!(permanent.controller, player);
            assert!(permanent.kinds & 2 != 0 && permanent.tapped);
            assert_eq!(old.hand_count, new.hand_count);
            self.note(
                coverage,
                REEF_LAND,
                json!({
                    "packet": packet.id, "looked_at": land.reference,
                    "entered": permanent.reference, "controller": player,
                }),
            );
        } else {
            assert_eq!(look.remaining.len(), 1);
            assert_eq!(new.hand_count, old.hand_count + 1);
            let looked_at = look.remaining[0].reference;
            if after.viewer == player {
                let card = object(after, looked_at.card).expect("owner sees Reef card in hand");
                assert_eq!(card.zone, Zone::Hand);
                assert_ne!(card.reference, looked_at);
            }
            self.note(
                coverage,
                REEF_HAND,
                json!({
                    "packet": packet.id, "looked_at": looked_at, "controller": player,
                }),
            );
        }
    }

    fn record_paired_search(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        packet: &SpellView,
    ) {
        let search = before
            .search_choice
            .as_ref()
            .expect("Symmetry private search");
        let player = before.viewer;
        assert_eq!((search.maximum, search.reveal), (1, false));
        assert_eq!(search.destination, SearchDestination::Top);
        assert!(search.cards.iter().all(|card| card.owner == player));
        assert_eq!(search.selected.len(), usize::from(!search.cards.is_empty()));
        let selected = search.selected.first().map(|id| {
            search
                .cards
                .iter()
                .find(|card| card.id == *id)
                .unwrap()
                .reference
        });
        if live_packet(after, packet.id) {
            let next = after
                .search_choice
                .as_ref()
                .expect("second player searches");
            assert_eq!(after.viewer, player.other());
            assert!(next.cards.iter().all(|card| card.owner == after.viewer));
            let saved = after
                .optional_search_sequence
                .as_ref()
                .unwrap()
                .simultaneous
                .unwrap();
            assert_eq!(saved[player.index()], None);
            if let Some(selected) = selected {
                self.first_search.insert(packet.id, (player, selected));
            }
        } else if let (Some(first), Some(second)) = (self.first_search.remove(&packet.id), selected)
        {
            assert_eq!(first.0, player.other());
            let (visible, hidden) = if after.viewer == player {
                (second, first.1)
            } else {
                (first.1, second)
            };
            assert_eq!(
                after.known_library_top[after.viewer.index()].map(|card| card.object),
                Some(visible)
            );
            if before.players[after.viewer.other().index()].library_count > 1 {
                assert!(
                    after.known_library_top[after.viewer.other().index()]
                        .is_none_or(|card| card.object != hidden)
                );
            }
            self.note(
                coverage,
                PAIRED_TOP,
                json!({
                    "packet": packet.id, "first": first, "second": (player, second),
                }),
            );
        }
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
        if card.name() == "Skyknight Vanguard" {
            let mut soldiers = after.objects.iter().filter(|object| {
                object.zone == Zone::Battlefield
                    && object.controller == player
                    && object.is_token()
                    && object.has_subtype("Soldier")
                    && permanent(before, object.reference).is_none()
            });
            let soldier = soldiers.next().expect("Vanguard created a Soldier");
            assert!(soldiers.next().is_none());
            assert_eq!(soldier.colors, 1 << ChoiceColor::White.index());
            assert!(soldier.tapped && after.attackers.contains(&soldier.id));
            self.note(
                coverage,
                VANGUARD,
                json!({
                    "source": source, "packet": packet.id, "soldier": soldier.reference,
                }),
            );
            return;
        }
        let Some((old, new)) = permanent(before, source).zip(permanent(after, source)) else {
            return;
        };
        match card.name() {
            "Woodland Champion" => {
                let event = packet.event_object.as_ref().expect("token entry receipt");
                let objects = event
                    .semantic_objects
                    .as_deref()
                    .map_or(1, |group| 1 + group.len());
                assert_eq!(
                    new.counters.plus_one - old.counters.plus_one,
                    objects as u64
                );
                if objects > 1 {
                    self.note(coverage, WOODLAND_BATCH, json!({
                        "source": source, "packet": packet.id, "event": event, "placed": objects,
                    }));
                }
            }
            "Bloodthirsty Aerialist" => {
                let life = packet.life_event.expect("life gain receipt");
                assert_eq!(life.player, player);
                assert!(life.amount > 0);
                assert_eq!(new.counters.plus_one - old.counters.plus_one, 1);
                self.note(
                    coverage,
                    AERIALIST,
                    json!({
                        "source": source, "packet": packet.id, "life_gain": life.amount,
                    }),
                );
            }
            "Chandra's Spitfire" => {
                let damage = packet.damage_event.expect("damage receipt");
                assert_eq!(damage.player, player.other());
                assert!(!damage.combat && damage.amount > 0);
                assert_eq!(new.power - old.power, 3);
                self.note(
                    coverage,
                    SPITFIRE,
                    json!({
                        "source": source, "packet": packet.id, "damage": damage.amount,
                    }),
                );
            }
            _ => {}
        }
    }
}

impl Mechanics for M20Mechanics {
    fn preferred_action(&self, view: &Observation, actions: &[Action]) -> Option<usize> {
        let search = view.search_choice.as_ref()?;
        if search.destination != SearchDestination::Top || !search.selected.is_empty() {
            return None;
        }
        // Use the private searcher's visible land supply. Avoid using a tutor
        // to fetch another tutor when it can advance a board instead.
        let land_supply = view
            .objects
            .iter()
            .filter(|object| {
                object.kinds & 2 != 0
                    && ((object.zone == Zone::Battlefield && object.controller == view.viewer)
                        || (object.zone == Zone::Hand && object.owner == view.viewer))
            })
            .count();
        actions
            .iter()
            .enumerate()
            .filter_map(|(index, action)| {
                let Action::ChooseSearch { card } = action else {
                    return None;
                };
                let card = search.cards.iter().find(|object| object.id == *card)?.card;
                Some((
                    index,
                    (
                        card.name() != "Scheming Symmetry",
                        card.is_land() == (land_supply < 3),
                        card.is_creature(),
                    ),
                ))
            })
            .max_by_key(|&(_, score)| score)
            .map(|(index, _)| index)
    }

    fn record(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        if let Action::BeginOnBattlefield { object: source } = action {
            let old = object(before, source.card).expect("opening-hand Leyline");
            assert_eq!(old.zone, Zone::Hand);
            assert_eq!(old.card.name(), "Leyline of Abundance");
            let leyline = entered(after, *source).expect("opening-hand Leyline entered");
            assert_eq!(leyline.card, old.card);
            assert_eq!(leyline.controller, before.viewer);
            self.note(coverage, LEYLINE, json!({
                "controller": leyline.controller, "opened": source, "entered": leyline.reference,
            }));
        }

        let packet = before.resolving.as_ref().or_else(|| {
            let top = before.stack.last()?;
            (matches!(action, Action::Pass) && after.stack.iter().all(|item| item.id != top.id))
                .then_some(top)
        });
        let Some(packet) = packet else { return };
        let Some((source, card)) = packet.source_identity() else {
            return;
        };

        match (card.name(), action) {
            ("Risen Reef", Action::FinishLibrarySelection) => {
                self.record_reef(coverage, before, after, packet);
            }
            ("Scheming Symmetry", Action::FinishSearch) => {
                self.record_paired_search(coverage, before, after, packet);
            }
            ("Blood for Bones", _) => {
                for old in before.objects.iter().filter(|object| {
                    object.zone == Zone::Graveyard && object.owner == packet.controller
                }) {
                    if let Some(returned) = entered(after, old.reference) {
                        assert!(old.is_creature());
                        assert_eq!(returned.controller, packet.controller);
                        assert_eq!(returned.card, old.card);
                        self.note(
                            coverage,
                            BLOOD_FOR_BONES,
                            json!({
                                "packet": packet.id, "graveyard": old.reference,
                                "returned": returned.reference, "card": returned.card,
                            }),
                        );
                    }
                }
            }
            ("Veil of Summer", _) if !live_packet(after, packet.id) => {
                let colors = (1 << ChoiceColor::Blue.index()) | (1 << ChoiceColor::Black.index());
                let player = packet.controller;
                assert_eq!(
                    after.players[player.index()].hexproof_colors_until_end_turn & colors,
                    colors
                );
                self.note(
                    coverage,
                    VEIL,
                    json!({"packet": packet.id, "controller": player}),
                );
            }
            _ => {}
        }

        if matches!(packet.kind, StackKind::TriggeredAbility { .. })
            && !live_packet(after, packet.id)
        {
            self.record_trigger(coverage, before, after, packet, source, card);
        }
    }

    fn receipts(&self) -> Option<&[Value]> {
        Some(&self.receipts)
    }
}

#[test]
fn core_set_2020_complete_games_exercise_five_colors_and_set_interactions() {
    let members = members(SET, MEMBER_COUNT);
    let workload: Workload = serde_json::from_str(DECKS).unwrap();
    let decks: BTreeSet<_> = workload
        .pairings
        .iter()
        .flat_map(|pair| [&pair.p0, &pair.p1])
        .collect();
    assert_eq!(decks.len(), 6);
    assert_eq!(workload.pairings.len(), 6);

    let mut coverage = WorkloadCoverage::default();
    for pair in 0..workload.pairings.len() {
        run_pair::<M20Mechanics>("m20", &workload, &members, pair, &mut coverage);
    }
    assert_eq!(coverage.games, 24);
    assert_eq!(coverage.cast_colors, 31);
    assert!(coverage.private_branches > 0);
    for event in [
        REEF_LAND,
        REEF_HAND,
        WOODLAND_BATCH,
        LEYLINE,
        VANGUARD,
        PAIRED_TOP,
        AERIALIST,
        BLOOD_FOR_BONES,
        SPITFIRE,
        VEIL,
    ] {
        assert!(
            coverage.events.contains_key(event),
            "M20 games did not exercise {event}"
        );
    }
}

#[test]
fn every_core_set_2020_identity_is_playable() {
    for (name, oracle) in members(SET, MEMBER_COUNT) {
        let card = Card::from_name(&name).unwrap_or_else(|| panic!("missing {name}"));
        assert_eq!(card.info().oracle_id, Some(oracle.as_str()));
        assert!(card.is_supported(), "gated {name}");
    }
}
