//! Complete constructed games using only physical Shadows over Innistrad cards.
use rustmage::*;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

#[path = "support/complete_games.rs"]
mod complete_games;
use complete_games::*;

const SOI: &str = include_str!("../data/sets/soi.json");
const DECKS: &str = include_str!("../data/decks/soi-set.json");
const SOI_MEMBERS: usize = 287;

const CLUE: &str = "An investigated Clue was sacrificed and its own ability drew a card";
const MADNESS: &str = "A discarded card was cast from exile for its printed Madness price";
const DELIRIUM: &str = "Four graveyard card types enabled a visible Delirium bonus";
const WEREWOLF: &str = "A Werewolf transformed at upkeep after a turn with no spells";
const REVERT: &str = "A Werewolf transformed back after one player cast at least two spells";
const SKULK: &str = "A stronger creature could block a different attacker but not the skulker";

#[derive(Clone, Copy)]
struct Investigation {
    packet: u64,
    source: ObjectRef,
    name: &'static str,
    player: Player,
}

struct MadnessDiscard {
    hand: ObjectRef,
    exile: ObjectRef,
    card: Card,
    player: Player,
    accepted_price: Option<ManaCost>,
}

#[derive(Default)]
struct ShadowsMechanics {
    events: BTreeSet<&'static str>,
    receipts: Vec<Value>,
    investigated: BTreeMap<ObjectRef, Investigation>,
    sacrificed: BTreeMap<u64, (ObjectRef, Investigation)>,
    madness: BTreeMap<CardId, MadnessDiscard>,
    previous_casts: Option<[u64; 2]>,
}

fn object(view: &Observation, id: CardId) -> Option<&ObjectView> {
    view.objects.iter().find(|row| row.id == id)
}

fn permanent(view: &Observation, reference: ObjectRef) -> Option<&ObjectView> {
    object(view, reference.card).filter(|row| {
        row.zone == Zone::Battlefield && !row.phased_out && row.reference == reference
    })
}

fn resolved<'a>(
    before: &'a Observation,
    after: &Observation,
    action: &Action,
) -> Option<&'a SpellView> {
    let packet = before.resolving.as_ref().or_else(|| {
        if matches!(action, Action::Pass) {
            before.stack.last()
        } else {
            None
        }
    })?;
    (!packet.is_copy
        && after.resolving.as_ref().is_none_or(|p| p.id != packet.id)
        && after.stack.iter().all(|p| p.id != packet.id))
    .then_some(packet)
}

fn madness_price(name: &str) -> Option<ManaCost> {
    Some(match name {
        "Fiery Temper" => ManaCost::RED,
        "Alms of the Vein" => ManaCost::BLACK,
        "Just the Wind" => ManaCost::BLUE,
        "Bloodmad Vampire" => ManaCost::with_symbols(1, &[ChoiceColor::Red]),
        "Incorrigible Youths" => ManaCost::with_symbols(2, &[ChoiceColor::Red]),
        "Twins of Maurer Estate" => ManaCost::with_symbols(2, &[ChoiceColor::Black]),
        _ => return None,
    })
}

fn available_madness(view: &Observation, row: &ObjectView) -> bool {
    if row.zone != Zone::Hand || row.owner != view.viewer {
        return false;
    }
    let Some(price) = madness_price(row.name()) else {
        return false;
    };
    // Each of the six prices above has one colored symbol. Count each
    // two-color land only once toward the total available mana.
    let pool = view.players[view.viewer.index()].mana;
    let mut total = pool.into_iter().sum::<u32>();
    let mut colored = pool
        .iter()
        .zip(price.colored)
        .any(|(&have, need)| need != 0 && have != 0);
    for land in view.objects.iter().filter(|land| {
        land.zone == Zone::Battlefield
            && land.controller == view.viewer
            && land.card.is_land()
            && !land.tapped
    }) {
        total += 1;
        colored |= match land.name() {
            "Mountain" => price.colored[3] != 0,
            "Swamp" => price.colored[2] != 0,
            "Island" => price.colored[1] != 0,
            "Foreboding Ruins" => price.colored[2] != 0 || price.colored[3] != 0,
            "Highland Lake" => price.colored[1] != 0 || price.colored[3] != 0,
            "Choked Estuary" => price.colored[1] != 0 || price.colored[2] != 0,
            _ => false,
        };
    }
    colored && total > price.generic
}

fn graveyard_types(view: &Observation, player: Player) -> u16 {
    view.objects
        .iter()
        .filter(|row| row.zone == Zone::Graveyard && row.owner == player && !row.is_token())
        .fold(0, |types, row| types | row.card.kind_mask())
}

fn werewolf_front(name: &str) -> bool {
    matches!(
        name,
        "Village Messenger"
            | "Hinterland Logger"
            | "Duskwatch Recruiter"
            | "Lambholt Pacifist"
            | "Kessig Forgemaster"
            | "Breakneck Rider"
            | "Hermit of the Natterknolls"
    )
}

impl ShadowsMechanics {
    fn note(&mut self, coverage: &mut Coverage, event: &'static str, details: Value) {
        if self.events.insert(event) {
            coverage.note(event);
            self.receipts
                .push(json!({"event": event, "details": details}));
        }
    }

    fn record_clue(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        resolved: Option<&SpellView>,
    ) {
        for ability in &after.stack {
            if !matches!(ability.kind, StackKind::ActivatedAbility { .. })
                || before.stack.iter().any(|prior| prior.id == ability.id)
            {
                continue;
            }
            let Some((clue, _)) = ability.source_identity() else {
                continue;
            };
            let Some(investigation) = self.investigated.get(&clue) else {
                continue;
            };
            let seat = ability.controller.index();
            if investigation.player == ability.controller
                && permanent(before, clue).is_some_and(|row| row.controller == ability.controller)
                && permanent(after, clue).is_none()
                && after.players[seat].permanents_sacrificed_this_turn
                    == before.players[seat].permanents_sacrificed_this_turn + 1
            {
                self.sacrificed.insert(ability.id, (clue, *investigation));
            }
        }
        let Some(packet) = resolved else { return };
        let Some((source, card)) = packet.source_identity() else {
            return;
        };
        let seat = packet.controller.index();
        if let Some((clue, investigation)) = self.sacrificed.remove(&packet.id) {
            assert_eq!(source, clue);
            assert_eq!(packet.controller, investigation.player);
            let old = before.players[seat].cards_drawn_this_turn;
            let new = after.players[seat].cards_drawn_this_turn;
            assert_eq!(new, old + 1);
            self.note(
                coverage,
                CLUE,
                json!({
                    "investigator": investigation.name, "source": investigation.source,
                    "investigation_packet": investigation.packet, "controller": packet.controller,
                    "clue": clue, "ability": packet.id, "draws": [old, new],
                }),
            );
            return;
        }
        let investigates = match packet.kind {
            StackKind::TriggeredAbility { .. } => matches!(
                card.name(),
                "Thraben Inspector"
                    | "Drownyard Explorers"
                    | "Tireless Tracker"
                    | "Bygone Bishop"
                    | "Byway Courier"
                    | "Erdwal Illuminator"
                    | "Bearer of Overwhelming Truths"
                    | "Briarbridge Patrol"
            ),
            StackKind::Spell => matches!(card.name(), "Press for Answers" | "Confront the Unknown"),
            _ => false,
        };
        if !investigates {
            return;
        }
        for clue in after.objects.iter().filter(|row| {
            row.zone == Zone::Battlefield
                && row.controller == packet.controller
                && row.is_token()
                && row.card.is_artifact()
                && row.has_subtype("Clue")
                && permanent(before, row.reference).is_none()
        }) {
            self.investigated.insert(
                clue.reference,
                Investigation {
                    packet: packet.id,
                    source,
                    name: card.name(),
                    player: packet.controller,
                },
            );
        }
    }

    fn record_madness(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        for prior in before.objects.iter().filter(|row| {
            row.zone == Zone::Hand
                && row.owner == before.viewer
                && madness_price(row.name()).is_some()
        }) {
            if let Some(exiled) = object(after, prior.id).filter(|row| {
                row.zone == Zone::Exile
                    && row.reference != prior.reference
                    && row.card == prior.card
            }) {
                self.madness.insert(
                    prior.id,
                    MadnessDiscard {
                        hand: prior.reference,
                        exile: exiled.reference,
                        card: prior.card,
                        player: prior.owner,
                        accepted_price: None,
                    },
                );
            }
        }
        if let Action::CastExiledDuringResolution { object, .. } = *action
            && let Some(discard) = self.madness.get_mut(&object.card)
            && object == discard.exile
            && before.viewer == discard.player
            && let Some(offer) = &before.resolution_free_casts
            && offer.origin == Zone::Exile
            && offer.remaining.contains(&object)
        {
            assert_eq!(offer.alternative_cost, madness_price(discard.card.name()));
            discard.accepted_price = offer.alternative_cost;
        }
        for packet in &after.stack {
            let (Some(cast), Some((source, card))) = (packet.cast, packet.source_identity()) else {
                continue;
            };
            if packet.kind != StackKind::Spell
                || packet.is_copy
                || cast.method != CastMethod::Madness
            {
                continue;
            }
            let Some(discard) = self.madness.get(&source.card) else {
                continue;
            };
            let Some(price) = discard.accepted_price else {
                continue;
            };
            assert_eq!(cast.origin, Zone::Exile);
            assert_eq!(cast.caster, discard.player);
            assert_ne!(source, discard.exile);
            assert_eq!(card, discard.card);
            assert_eq!(cast.payment.into_iter().sum::<u32>(), price.generic + 1);
            assert!(
                cast.payment
                    .iter()
                    .zip(price.colored)
                    .all(|(&paid, need)| paid >= need)
            );
            self.note(coverage, MADNESS, json!({
                "spell": source, "name": card.name(), "packet": packet.id, "caster": cast.caster,
                "hand": discard.hand, "exile": discard.exile, "price": price, "paid": cast.payment,
            }));
            return;
        }
    }

    fn record_delirium(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        resolved: Option<&SpellView>,
    ) {
        for player in [Player::P0, Player::P1] {
            let types = graveyard_types(after, player);
            if types.count_ones() < 4 {
                continue;
            }
            let prior_types = graveyard_types(before, player);
            for scavenger in after.objects.iter().filter(|row| {
                row.zone == Zone::Battlefield
                    && row.controller == player
                    && row.name() == "Moldgraf Scavenger"
            }) {
                let crossing = prior_types.count_ones() < 4
                    && permanent(before, scavenger.reference).is_some_and(|old| {
                        old.controller == player
                            && old.counters == scavenger.counters
                            && old.toughness == scavenger.toughness
                            && old.power + 3 == scavenger.power
                    });
                let entering = resolved.is_some_and(|packet| {
                    packet.kind == StackKind::Spell
                        && packet.controller == player
                        && packet.source_identity().is_some_and(|(spell, card)| {
                            spell.card == scavenger.id
                                && spell != scavenger.reference
                                && card == scavenger.card
                        })
                        && scavenger.power == 3
                        && scavenger.toughness == 4
                        && scavenger.counters.is_empty()
                });
                if crossing || entering {
                    self.note(coverage, DELIRIUM, json!({
                        "name": scavenger.name(), "source": scavenger.reference, "controller": player,
                        "prior_types": prior_types, "types": types, "crossed_threshold": crossing,
                        "power": scavenger.power, "toughness": scavenger.toughness,
                    }));
                    return;
                }
            }
            let Some(packet) = resolved.filter(|packet| {
                packet.controller == player
                    && matches!(packet.kind, StackKind::TriggeredAbility { .. })
            }) else {
                continue;
            };
            let Some((source, card)) = packet.source_identity() else {
                continue;
            };
            if card.name() == "Soul Swallower"
                && before.step == Step::Upkeep
                && before.active == player
                && let Some(old) = permanent(before, source)
                && let Some(new) = permanent(after, source)
            {
                let start = old.counters.get(CounterKind::PlusOne);
                let end = new.counters.get(CounterKind::PlusOne);
                assert_eq!(end, start + 3);
                self.note(coverage, DELIRIUM, json!({
                    "packet": packet.id, "source": source, "name": card.name(), "controller": player,
                    "types": types, "plus_one_counters": [start, end],
                }));
                return;
            }
            if card.name() == "Inexorable Blob"
                && permanent(before, source).is_some_and(|row| row.attacking)
                && let Some(ooze) = after.objects.iter().find(|row| {
                    row.zone == Zone::Battlefield
                        && row.controller == player
                        && row.is_token()
                        && row.has_subtype("Ooze")
                        && row.attacking
                        && row.tapped
                        && row.power == 3
                        && row.toughness == 3
                        && row.colors == 16
                        && permanent(before, row.reference).is_none()
                })
            {
                self.note(coverage, DELIRIUM, json!({
                    "packet": packet.id, "source": source, "name": card.name(), "controller": player,
                    "types": types, "attacking_ooze": ooze.reference,
                }));
                return;
            }
        }
    }

    fn record_werewolf(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        packet: &SpellView,
    ) {
        if before.step != Step::Upkeep || !matches!(packet.kind, StackKind::TriggeredAbility { .. })
        {
            return;
        }
        let Some((source, definition)) = packet.source_identity() else {
            return;
        };
        let (Some(old), Some(new)) = (permanent(before, source), permanent(after, source)) else {
            return;
        };
        if definition != old.card
            || old.card == new.card
            || !werewolf_front(old.card.front_face().name())
        {
            return;
        }
        let casts = self
            .previous_casts
            .expect("Werewolf upkeep needs a completed turn");
        let event = if werewolf_front(old.name()) {
            assert_eq!(casts, [0, 0]);
            assert_eq!(old.card.back_face(), Some(new.card));
            WEREWOLF
        } else {
            assert!(casts.iter().any(|&count| count >= 2));
            assert_eq!(new.card.back_face(), Some(old.card));
            REVERT
        };
        self.note(
            coverage,
            event,
            json!({
                "source": source, "packet": packet.id, "turn": before.turn, "prior_casts": casts,
                "before_face": old.name(), "after_face": new.name(),
            }),
        );
    }

    fn record_skulk(&mut self, coverage: &mut Coverage, view: &Observation) {
        if view.step != Step::Blockers || view.viewer == view.active {
            return;
        }
        for attacker in view.objects.iter().filter(|row| {
            row.zone == Zone::Battlefield
                && row.attacking
                && row.controller == view.active
                && matches!(
                    row.name(),
                    "Rancid Rats"
                        | "Farbog Revenant"
                        | "Furtive Homunculus"
                        | "Uninvited Geist"
                        | "Pale Rider of Trostad"
                )
                && row.keywords.contains(Keywords::SKULK)
        }) {
            for candidate in &view.actions {
                let Action::Block {
                    blocker,
                    attacker: other,
                } = *candidate
                else {
                    continue;
                };
                let defender = object(view, blocker).unwrap();
                if other == attacker.id {
                    assert!(
                        defender.power <= attacker.power,
                        "illegal skulk block {candidate:?}"
                    );
                } else if defender.power > attacker.power && !self.events.contains(SKULK) {
                    // The legal alternative establishes that the blocker
                    // is still available at this point in the declaration.
                    assert!(!defender.tapped);
                    assert_eq!(defender.controller, view.viewer);
                    let rejected = Action::Block {
                        blocker,
                        attacker: attacker.id,
                    };
                    assert!(!view.actions.contains(&rejected));
                    self.note(coverage, SKULK, json!({
                        "skulker": attacker.reference, "name": attacker.name(), "power": attacker.power,
                        "blocker": defender.reference, "blocker_power": defender.power,
                        "other_attacker": object(view, other).unwrap().reference,
                        "legal_block": candidate, "forbidden_block": rejected,
                    }));
                }
            }
        }
    }
}

impl Mechanics for ShadowsMechanics {
    fn preferred_action(&self, before: &Observation, actions: &[Action]) -> Option<usize> {
        let missing = |event| !self.events.contains(event);
        if missing(MADNESS)
            && let Some(index) = actions.iter().position(|action| match *action {
                Action::CastExiledDuringResolution { object, .. } => {
                    self.madness.get(&object.card).is_some_and(|discard| {
                        discard.exile == object && discard.player == before.viewer
                    })
                }
                Action::ChooseAdditionalCost { object: selected }
                | Action::ChooseEffectObject { object: selected } => object(before, selected.card)
                    .is_some_and(|row| row.reference == selected && available_madness(before, row)),
                Action::Discard { card } => {
                    object(before, card).is_some_and(|row| available_madness(before, row))
                }
                _ => false,
            })
        {
            return Some(index);
        }
        if let Some((_, card)) = before
            .announcing
            .as_ref()
            .and_then(SpellView::source_identity)
            && let Some(index) = actions.iter().position(|action| match *action {
                Action::ChooseTarget {
                    target: Target::Player(player),
                } => card.name() == "Fiery Temper" && player != before.viewer,
                Action::ChooseTarget {
                    target: Target::Card(id),
                } => object(before, id).is_some_and(|target| match card.name() {
                    "Just the Wind"
                    | "Press for Answers"
                    | "Dead Weight"
                    | "Declaration in Stone" => target.controller != before.viewer,
                    "Confront the Unknown" => target.controller == before.viewer,
                    _ => false,
                }),
                _ => false,
            })
        {
            return Some(index);
        }

        // Leave a stronger defender available when two opposing creatures,
        // including a skulker, can attack on the next turn.
        if missing(SKULK)
            && before.step == Step::Attackers
            && actions.contains(&Action::FinishAttackers)
        {
            let opponents = before.objects.iter().filter(|row| {
                row.zone == Zone::Battlefield
                    && row.is_creature()
                    && row.controller != before.viewer
            });
            if opponents.clone().count() >= 2
                && let Some(power) = opponents
                    .filter(|row| row.keywords.contains(Keywords::SKULK))
                    .map(|row| row.power)
                    .min()
                && let Some(held) = actions.iter().find_map(|action| {
                    let Action::Attack { card } = *action else {
                        return None;
                    };
                    object(before, card)
                        .filter(|row| row.power > power)
                        .map(|row| row.id)
                })
            {
                return actions
                    .iter()
                    .position(|action| matches!(*action, Action::Attack { card } if card != held))
                    .or_else(|| {
                        actions
                            .iter()
                            .position(|action| *action == Action::FinishAttackers)
                    });
            }
        }
        if before.decision != "priority" || !before.stack.is_empty() {
            return None;
        }
        if let Some(index) = actions
            .iter()
            .position(|action| matches!(action, Action::PlayLand { .. }))
        {
            return Some(index);
        }
        // Let the next upkeep check both players' recorded casts. Lands and
        // combat still proceed during this quiet turn.
        if missing(WEREWOLF)
            && before.viewer == before.active
            && before
                .players
                .iter()
                .all(|seat| seat.spells_cast_this_turn == 0)
            && before.objects.iter().any(|row| {
                row.zone == Zone::Battlefield
                    && row.controller == before.viewer
                    && werewolf_front(row.name())
            })
        {
            return actions.iter().position(|action| *action == Action::Pass);
        }
        if let Some(index) = actions.iter().position(|action| {
            let Action::AnnounceActivate { card, .. } = *action else {
                return false;
            };
            let Some(row) = object(before, card) else {
                return false;
            };
            missing(CLUE) && self.investigated.contains_key(&row.reference)
                || missing(DELIRIUM) && row.name() == "Vessel of Nascency"
                || missing(MADNESS)
                    && matches!(
                        row.name(),
                        "Insolent Neonate" | "Heir of Falkenrath" | "Ravenous Bloodseeker"
                    )
                    && before
                        .objects
                        .iter()
                        .any(|candidate| available_madness(before, candidate))
        }) {
            return Some(index);
        }
        actions.iter().position(|action| {
            let (Action::AnnounceCast { card } | Action::Cast { card, .. }) = *action else {
                return false;
            };
            object(before, card).is_some_and(|row| match row.name() {
                "Insolent Neonate" | "Heir of Falkenrath" | "Ravenous Bloodseeker" => {
                    missing(MADNESS)
                }
                "Moldgraf Scavenger"
                | "Inexorable Blob"
                | "Soul Swallower"
                | "Vessel of Nascency"
                | "Crow of Dark Tidings"
                | "Fork in the Road" => missing(DELIRIUM),
                "Drownyard Explorers" | "Thraben Inspector" | "Tireless Tracker" => missing(CLUE),
                name => missing(WEREWOLF) && werewolf_front(name),
            })
        })
    }

    fn record(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        let packet = resolved(before, after, action);
        if !self.events.contains(CLUE) {
            self.record_clue(coverage, before, after, packet);
        }
        if !self.events.contains(MADNESS) {
            self.record_madness(coverage, before, after, action);
        }
        if !self.events.contains(DELIRIUM) {
            self.record_delirium(coverage, before, after, packet);
        }
        if let Some(packet) = packet {
            self.record_werewolf(coverage, before, after, packet);
        }
        if before.turn != after.turn {
            self.previous_casts = Some(
                before
                    .players
                    .each_ref()
                    .map(|seat| seat.spells_cast_this_turn),
            );
        }
        self.record_skulk(coverage, before);
    }

    fn receipts(&self) -> Option<&[Value]> {
        Some(&self.receipts)
    }
}

#[test]
fn shadows_over_innistrad_complete_games_exercise_exact_rules_interactions() {
    let allowed = members(SOI, SOI_MEMBERS);
    let workload: Workload = serde_json::from_str(DECKS).unwrap();
    assert_eq!(workload.pairings.len(), 8);
    let mut coverage = WorkloadCoverage::default();
    for pair in 0..workload.pairings.len() {
        run_pair::<ShadowsMechanics>("soi", &workload, &allowed, pair, &mut coverage);
    }
    assert_eq!(coverage.games, 32);
    assert_eq!(coverage.cast_colors, 31);
    assert!(coverage.private_branches > 0);
    for event in [CLUE, MADNESS, DELIRIUM, WEREWOLF, REVERT, SKULK] {
        assert!(
            coverage.events.contains_key(event),
            "SOI games did not exercise {event}. Witnessed {:?}",
            coverage.events
        );
    }
}

#[test]
fn every_shadows_over_innistrad_identity_is_supported() {
    let mut transforms = 0;
    for (name, oracle) in members(SOI, SOI_MEMBERS) {
        let card = Card::from_name(&name).unwrap_or_else(|| panic!("missing {name}"));
        assert!(card.is_supported(), "gated {name}");
        assert_eq!(card.info().oracle_id, Some(oracle.as_str()));
        if let Some((front_name, back_name)) = name.split_once(" // ") {
            let back = card
                .back_face()
                .unwrap_or_else(|| panic!("missing back of {name}"));
            assert!(back.is_supported(), "gated {back_name}");
            assert_eq!(card.name(), front_name);
            assert_eq!(back.name(), back_name);
            assert_eq!(back.face_parent(), Some(card));
            transforms += 1;
        } else {
            assert!(card.back_face().is_none(), "unexpected back of {name}");
        }
    }
    assert_eq!(transforms, 33);
}
