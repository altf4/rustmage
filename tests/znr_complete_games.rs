//! Complete deterministic games with the audited Zendikar Rising card pool.
use rustmage::*;
use serde_json::{Value, json};
use std::collections::BTreeSet;

#[path = "support/complete_games.rs"]
mod complete_games;
use complete_games::*;

const KICKED_CAST: &str = "A kicked spell was cast";
const KICKED_PAYOFF: &str = "A kicked spell produced a card-specific result";
const PARTY: &str = "Party size changed a payment or resolved effect";
const LANDFALL: &str = "A landfall trigger changed the game";
const FRONT_SPELL: &str = "A modal front-face spell was cast";
const BACK_LAND: &str = "A modal spell card entered on its tapped land face";
const PATHWAY: &str = "A Pathway entered on its back face";
const EQUIPMENT: &str = "Equipment newly attached to a creature";
const COUNTERS: &str = "A counter creature entered with its printed counters";
const ROGUE_MILL: &str = "A Rogue combat trigger milled an opponent";
const PRIVATE_SEARCH: &str = "A private library search moved a selected card";
const OUTSIDE_ANGEL: &str = "Legion Angel moved a sideboard copy into hand";
const WARRIOR_EQUIPMENT: &str = "A Warrior gained double strike from becoming equipped";

const SET: &str = include_str!("../data/sets/znr.json");
const DECKS: &str = include_str!("../data/decks/znr-set-only.json");

#[derive(Default)]
struct ZendikarMechanics {
    receipts: Vec<Value>,
}

fn object(view: &Observation, id: CardId) -> Option<&ObjectView> {
    view.objects.iter().find(|object| object.id == id)
}

fn battlefield(view: &Observation, reference: ObjectRef) -> Option<&ObjectView> {
    object(view, reference.card)
        .filter(|object| object.reference == reference && object.zone == Zone::Battlefield)
}

fn party_size(view: &Observation, player: Player) -> usize {
    let mut assignments = [false; 16];
    assignments[0] = true;
    for creature in view.objects.iter().filter(|object| {
        object.zone == Zone::Battlefield && object.controller == player && object.kinds & 1 != 0
    }) {
        let previous = assignments;
        for (role, subtype) in ["Cleric", "Rogue", "Warrior", "Wizard"]
            .into_iter()
            .enumerate()
        {
            if creature.has_subtype(subtype) {
                for (filled, achievable) in previous.into_iter().enumerate() {
                    if achievable && filled & (1 << role) == 0 {
                        assignments[filled | (1 << role)] = true;
                    }
                }
            }
        }
    }
    (0usize..16)
        .filter(|&filled| assignments[filled])
        .map(|filled| filled.count_ones() as usize)
        .max()
        .expect("the empty assignment always exists")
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

fn life_delta(before: &Observation, after: &Observation, player: Player) -> i128 {
    after.players[player.index()].life - before.players[player.index()].life
}

fn library_loss(before: &Observation, after: &Observation, player: Player) -> usize {
    before.players[player.index()]
        .library_count
        .saturating_sub(after.players[player.index()].library_count)
}

impl ZendikarMechanics {
    fn note(&mut self, coverage: &mut Coverage, event: &'static str, effect: Value) {
        coverage.note(event);
        self.receipts
            .push(json!({"event": event, "result": effect}));
    }

    fn record_cast(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        spell: &SpellView,
    ) {
        let Some((object, card)) = spell.source_identity() else {
            return;
        };
        let Some(cast) = spell.cast else { return };
        if spell.kind != StackKind::Spell || spell.is_copy {
            return;
        }
        if cast.kicker == Some(true) {
            self.note(
                coverage,
                KICKED_CAST,
                json!({
                    "card": card.name(), "spell": spell.id, "caster": cast.caster,
                    "payment": cast.payment, "x": spell.x,
                }),
            );
        }
        if cast.face == CastFace::Normal
            && !card.is_land()
            && card.back_face().is_some_and(Card::is_land)
        {
            self.note(
                coverage,
                FRONT_SPELL,
                json!({
                    "face": card.name(), "spell": spell.id, "object": object,
                    "payment": cast.payment,
                }),
            );
        }
        if card.name() == "Spoils of Adventure" {
            let party = party_size(after, cast.caster);
            let paid: u32 = cast.payment.iter().copied().sum();
            if party > 0 && party_size(before, cast.caster) == party {
                assert_eq!(paid, 6 - party as u32, "Spoils actual price");
                self.note(coverage, PARTY, json!({
                    "card": card.name(), "spell": spell.id, "party": party, "payment": cast.payment,
                }));
            }
        }
    }

    fn record_resolution(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        packet: &SpellView,
    ) {
        let Some((source, card)) = packet.source_identity() else {
            return;
        };
        let player = packet.controller;
        let opponent = player.other();
        let source_view = object(after, source.card);
        let kicked_counters = match card.name() {
            "Gnarlid Colony" | "Skyclave Shade" => Some(2),
            "Moss-Pit Skeleton" => Some(3),
            _ => None,
        };
        if packet.kind == StackKind::Spell
            && !packet.is_copy
            && packet.cast.is_some_and(|cast| cast.kicker == Some(true))
            && let Some(expected) = kicked_counters
            && let Some(creature) = source_view.filter(|new| {
                new.zone == Zone::Battlefield && new.reference != source && new.card == card
            })
        {
            assert_eq!(creature.counters.plus_one, expected, "{}", card.name());
            self.note(
                coverage,
                KICKED_PAYOFF,
                json!({
                    "card": card.name(), "spell": packet.id, "entered": creature.reference,
                    "plus_one": creature.counters.plus_one,
                }),
            );
        }
        if !matches!(packet.kind, StackKind::TriggeredAbility { .. }) {
            return;
        }
        if card.name() == "Roost of Drakes"
            && (packet.entry_kicker_count.is_some() || packet.cast_event.is_some())
            && let Some(token) = after.objects.iter().find(|object| {
                object.zone == Zone::Battlefield
                    && object.controller == player
                    && object.is_token()
                    && object.has_subtype("Drake")
                    && battlefield(before, object.reference).is_none()
            })
        {
            assert_eq!((token.power, token.toughness), (2, 2));
            assert!(token.keywords.contains(Keywords::FLYING));
            self.note(
                coverage,
                KICKED_PAYOFF,
                json!({
                    "card": card.name(), "ability": packet.id, "token": token.reference,
                    "power": token.power, "toughness": token.toughness,
                }),
            );
        }
        if matches!(card.name(), "Malakir Blood-Priest" | "Shepherd of Heroes") {
            let party = party_size(before, player);
            let gain = life_delta(before, after, player);
            let multiplier = if card.name() == "Shepherd of Heroes" {
                2
            } else {
                1
            };
            if gain > 0 {
                assert_eq!(gain, (party * multiplier) as i128);
                if multiplier == 1 {
                    assert_eq!(life_delta(before, after, opponent), -gain);
                }
                self.note(coverage, PARTY, json!({
                    "card": card.name(), "ability": packet.id, "party": party, "life_gained": gain,
                }));
            }
        }

        let milled = library_loss(before, after, opponent);
        if matches!(card.name(), "Soaring Thought-Thief" | "Merfolk Windrobber") && milled > 0 {
            assert_eq!(
                milled,
                (usize::from(card.name() == "Soaring Thought-Thief") + 1)
                    .min(before.players[opponent.index()].library_count)
            );
            self.note(
                coverage,
                ROGUE_MILL,
                json!({
                    "card": card.name(), "ability": packet.id, "source": source,
                    "opponent": opponent, "milled": milled,
                }),
            );
        }

        if let Some(entrant) = packet.entering_object
            && let Some(land) = battlefield(before, entrant).filter(|land| land.kinds & 2 != 0)
        {
            let (power, counters) = battlefield(before, source)
                .zip(battlefield(after, source))
                .map_or((0, 0), |(old, new)| {
                    (
                        new.power - old.power,
                        new.counters.plus_one.saturating_sub(old.counters.plus_one),
                    )
                });
            let observed = match card.name() {
                "Ruin Crab" if milled > 0 => {
                    assert_eq!(
                        milled,
                        3.min(before.players[opponent.index()].library_count)
                    );
                    true
                }
                "Akoum Hellhound" | "Brushfire Elemental" | "Kazandu Mammoth" => power == 2,
                "Territorial Scythecat" => counters == 1,
                _ => false,
            };
            if observed {
                assert_eq!(land.controller, player);
                self.note(
                    coverage,
                    LANDFALL,
                    json!({
                        "card": card.name(), "ability": packet.id, "land": land.reference,
                        "land_name": land.name, "milled": milled, "power_change": power,
                        "plus_one_added": counters,
                    }),
                );
            }
        }
    }

    fn record_permanents(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        for new in after
            .objects
            .iter()
            .filter(|object| object.zone == Zone::Battlefield)
        {
            let old = battlefield(before, new.reference);
            if old.is_none() {
                if let Action::PlayLandBack { card } = action
                    && new.id == *card
                    && new.kinds & 2 != 0
                    && let Some(face) = new.face.as_ref().filter(|face| face.back)
                {
                    assert_eq!(face.physical_card.back_face(), Some(new.card));
                    let kind = if face.physical_card.is_land() {
                        Some(PATHWAY)
                    } else if new.tapped {
                        Some(BACK_LAND)
                    } else {
                        None
                    };
                    if let Some(event) = kind {
                        self.note(
                            coverage,
                            event,
                            json!({
                                "face": new.name, "physical": face.physical_card.name(),
                                "object": new.reference, "tapped": new.tapped,
                            }),
                        );
                    }
                }
                let printed = match new.name {
                    "Swarm Shambler" => Some(1),
                    "Hagra Constrictor" => Some(2),
                    "Grakmaw, Skyclave Ravager" => Some(3),
                    _ => None,
                };
                if let Some(printed) = printed
                    && new.counters.plus_one == printed
                {
                    self.note(
                        coverage,
                        COUNTERS,
                        json!({
                            "card": new.name, "object": new.reference, "plus_one": printed,
                        }),
                    );
                }
            }
            if new.has_subtype("Equipment")
                && let Some(bearer) = new.attached_to
                && old.and_then(|object| object.attached_to) != Some(bearer)
                && let Some(creature) =
                    battlefield(after, bearer).filter(|creature| creature.kinds & 1 != 0)
            {
                self.note(
                    coverage,
                    EQUIPMENT,
                    json!({
                        "card": new.name, "object": new.reference, "bearer": bearer,
                        "bearer_name": creature.name,
                    }),
                );
                if creature.has_subtype("Warrior")
                    && creature.keywords.contains(Keywords::DOUBLE_STRIKE)
                    && battlefield(before, bearer)
                        .is_some_and(|old| !old.keywords.contains(Keywords::DOUBLE_STRIKE))
                {
                    self.note(
                        coverage,
                        WARRIOR_EQUIPMENT,
                        json!({
                            "card": new.name, "object": new.reference, "warrior": bearer,
                        }),
                    );
                }
            }
        }
    }
}

impl Mechanics for ZendikarMechanics {
    fn preferred_action(&self, view: &Observation, actions: &[Action]) -> Option<usize> {
        if view.outside_choice.is_some()
            && let Some(index) = actions
                .iter()
                .position(|action| matches!(action, Action::ChooseOutsideCard { .. }))
        {
            return Some(index);
        }
        if !matches!(view.step, Step::Main1 | Step::Main2) {
            return None;
        }
        let land_count = view
            .objects
            .iter()
            .filter(|object| {
                object.zone == Zone::Battlefield
                    && object.controller == view.viewer
                    && object.kinds & 2 != 0
            })
            .count();
        actions.iter().position(|action| {
            let Action::PlayLandBack { card } = action else {
                return false;
            };
            object(view, *card).is_some_and(|object| object.card.is_land() || land_count < 4)
        })
    }

    fn record(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        for spell in after
            .stack
            .iter()
            .filter(|spell| before.stack.iter().all(|old| old.id != spell.id))
        {
            self.record_cast(coverage, before, after, spell);
        }
        if let Some(packet) = completed_item(before, after) {
            self.record_resolution(coverage, before, after, packet);
        }
        if matches!(action, Action::FinishSearch)
            && let Some(search) = &before.search_choice
            && !search.selected.is_empty()
            && library_loss(before, after, before.viewer) > 0
        {
            self.note(
                coverage,
                PRIVATE_SEARCH,
                json!({
                    "chooser": before.viewer, "picked": search.selected,
                    "cards_left_library": library_loss(before, after, before.viewer),
                    "destination": search.destination,
                }),
            );
        }
        if let Action::ChooseOutsideCard { index } = action
            && before
                .resolving
                .as_ref()
                .and_then(SpellView::source_identity)
                .is_some_and(|(_, card)| card.name() == "Legion Angel")
        {
            let choice = before.outside_choice.as_ref().expect("Legion Angel choice");
            let card =
                choice.pool.as_ref().expect("owner sees eligible cards")[usize::from(*index)];
            assert_eq!(card.name(), "Legion Angel");
            let moved = after
                .objects
                .iter()
                .find(|row| {
                    row.card == card
                        && row.owner == choice.owner
                        && row.zone == Zone::Hand
                        && after.known_hand.contains(&row.reference)
                        && object(before, row.id).is_none()
                })
                .expect("selected Angel is revealed in the owner's hand");
            let sideboard_size = |view: &Observation| {
                view.owned_outside
                    .as_ref()
                    .and_then(|pools| pools[choice.owner.index()].as_ref())
                    .map_or(0, Vec::len)
            };
            assert_eq!(sideboard_size(before), sideboard_size(after) + 1);
            self.note(
                coverage,
                OUTSIDE_ANGEL,
                json!({"chooser": choice.owner, "card": card.name(), "object": moved.reference}),
            );
        }
        self.record_permanents(coverage, before, after, action);
    }

    fn receipts(&self) -> Option<&[Value]> {
        Some(&self.receipts)
    }
}

#[test]
fn zendikar_rising_complete_games() {
    let set = members(SET, 270);
    let workload: Workload = serde_json::from_str(DECKS).unwrap();
    let decks: BTreeSet<_> = workload
        .pairings
        .iter()
        .flat_map(|pair| [&pair.p0, &pair.p1])
        .collect();
    assert_eq!((decks.len(), workload.pairings.len()), (6, 6));
    let mut coverage = WorkloadCoverage::default();
    for pair in 0..workload.pairings.len() {
        run_pair::<ZendikarMechanics>("znr", &workload, &set, pair, &mut coverage);
    }
    assert_eq!(coverage.games, 24);
    assert_eq!(coverage.cast_colors, 31);
    assert!(coverage.private_branches > 0);
    for event in [
        KICKED_CAST,
        KICKED_PAYOFF,
        PARTY,
        LANDFALL,
        FRONT_SPELL,
        BACK_LAND,
        PATHWAY,
        EQUIPMENT,
        COUNTERS,
        ROGUE_MILL,
        PRIVATE_SEARCH,
    ] {
        assert!(
            coverage.events.contains_key(event),
            "Zendikar Rising games did not exercise {event}"
        );
    }
}

#[test]
fn every_zendikar_rising_identity_is_playable() {
    for (name, oracle) in members(SET, 270) {
        let card = Card::from_name(&name).unwrap_or_else(|| panic!("missing {name}"));
        assert_eq!(card.info().oracle_id, Some(oracle.as_str()));
        assert!(card.is_supported(), "gated {name}");
    }
}
