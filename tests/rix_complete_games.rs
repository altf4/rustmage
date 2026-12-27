//! Played Rivals of Ixalan decks with receipts for exact, resolved interactions.
use rustmage::*;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

#[path = "support/complete_games.rs"]
mod complete_games;
use complete_games::*;

const SET: &str = include_str!("../data/sets/rix.json");
const DECKS: &str = include_str!("../data/decks/rix-set-only.json");
const MEMBER_COUNT: usize = 205;

const ASCEND: &str = "Ascend earned the city's blessing and enabled a printed effect";
const EXPLORE: &str = "Explore completed a printed sequence with exact reveal results";
const RAID: &str = "Siren Reaver entered after its paid Raid discount";
const ENRAGE: &str = "Damage to Frilled Deathspitter made it deal two to an opponent";
const PATH: &str = "Path of Mettle transformed after a qualifying declared attack";
const STORM: &str = "Storm the Vault made a Treasure from actual combat damage";
const TREASURE: &str = "A produced Treasure was sacrificed for actual colored mana";
const JOURNEY: &str = "Journey returned its exact dead host and returned as Atzal";
const REVEAL: &str = "A printed hand reveal paid a cast cost and the spell took effect";

const DEATHSPITTER: &str = "Frilled Deathspitter";
const METTLE: &str = "Path of Mettle";
const VAULT: &str = "Storm the Vault";
const JOURNEY_FRONT: &str = "Journey to Eternity";
const REAVER: &str = "Siren Reaver";
const JADELIGHT: &str = "Jadelight Ranger";
const ENTER: &str = "Enter the Unknown";
const SILVERGILL: &str = "Silvergill Adept";
const MIGRATION: &str = "Thunderherd Migration";
const ATTACK_KEYWORDS: Keywords = Keywords::FIRST_STRIKE
    .union(Keywords::DOUBLE_STRIKE)
    .union(Keywords::VIGILANCE)
    .union(Keywords::HASTE);

#[derive(Default)]
struct RivalsMechanics {
    events: BTreeSet<&'static str>,
    receipts: Vec<Value>,
    explore: Option<(ObjectRef, u64)>,
    extra_land: BTreeMap<Player, (u32, u64)>,
    land_plays: BTreeMap<Player, (u32, usize)>,
    declarations: BTreeMap<Player, (u32, Vec<(ObjectRef, Keywords)>)>,
    dead_hosts: BTreeMap<u64, (ObjectRef, ObjectRef)>,
    treasures: BTreeMap<ObjectRef, (u64, ObjectRef)>,
    reveals: BTreeMap<u64, ObjectRef>,
    revealed_draws: BTreeMap<ObjectRef, ObjectRef>,
    searched: BTreeMap<u64, ObjectRef>,
}

fn object(view: &Observation, id: CardId) -> Option<&ObjectView> {
    view.objects.iter().find(|row| row.id == id)
}

fn exact(view: &Observation, reference: ObjectRef) -> Option<&ObjectView> {
    object(view, reference.card).filter(|row| row.reference == reference)
}

fn returned(view: &Observation, old: ObjectRef, controller: Player) -> Option<&ObjectView> {
    object(view, old.card).filter(|row| {
        row.zone == Zone::Battlefield
            && row.controller == controller
            && row.reference.generation > old.generation
    })
}

fn controlled(view: &Observation, controller: Player) -> impl Iterator<Item = &ObjectView> {
    view.objects
        .iter()
        .filter(move |row| row.zone == Zone::Battlefield && row.controller == controller)
}

fn source_is(packet: &SpellView, name: &str) -> bool {
    packet
        .source_identity()
        .is_some_and(|(_, card)| card.name() == name)
}

fn packets(view: &Observation) -> impl Iterator<Item = &SpellView> {
    view.stack
        .iter()
        .chain(&view.waiting_triggers)
        .chain(&view.announcing)
}

fn finished<'a>(
    before: &'a Observation,
    after: &Observation,
    action: &Action,
) -> Option<&'a SpellView> {
    if let Some(packet) = &before.resolving {
        return after
            .resolving
            .as_ref()
            .is_none_or(|still| still.id != packet.id)
            .then_some(packet);
    }
    let packet = before.stack.last()?;
    (matches!(action, Action::Pass)
        && after.stack.iter().all(|still| still.id != packet.id)
        && after
            .resolving
            .as_ref()
            .is_none_or(|still| still.id != packet.id))
    .then_some(packet)
}

impl RivalsMechanics {
    fn note(&mut self, coverage: &mut Coverage, event: &'static str, details: Value) {
        if self.events.insert(event) {
            coverage.note(event);
            self.receipts
                .push(json!({"event": event, "details": details}));
        }
    }

    fn record_ascend(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
    ) {
        for player in [Player::P0, Player::P1] {
            let had_blessing = before.players[player.index()].citys_blessing;
            let has_blessing = after.players[player.index()].citys_blessing;
            assert!(!had_blessing || has_blessing);
            if had_blessing || !has_blessing {
                continue;
            }
            let count = controlled(after, player).count();
            if count < 10 {
                continue;
            }
            for source in controlled(after, player) {
                let subject = match source.name {
                    "Skymarcher Aspirant" => {
                        source.keywords.contains(Keywords::FLYING).then_some(source)
                    }
                    "Radiant Destiny" => controlled(after, player).find(|row| {
                        source.entry_choice
                            == Some(EntryChoiceValue::CreatureType(CreatureType::printed(
                                "Vampire",
                            )))
                            && row.has_subtype("Vampire")
                            && row.keywords.contains(Keywords::VIGILANCE)
                    }),
                    "Tendershoot Dryad" => controlled(after, player).find(|row| {
                        row.is_token()
                            && row.has_subtype("Saproling")
                            && row.power >= 3
                            && row.toughness >= 3
                    }),
                    _ => None,
                };
                if let Some(subject) = subject {
                    self.note(
                        coverage,
                        ASCEND,
                        json!({
                            "player": player, "permanents": count, "source": source.reference,
                            "affected": subject.reference, "ability": source.name,
                        }),
                    );
                    break;
                }
            }
        }
    }

    fn record_explore(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        let resolving = before.resolving.as_ref().or_else(|| before.stack.last());
        if let Some(packet) = resolving
            && let Some(result) = after.last_explore.as_ref()
            && before
                .last_explore
                .as_ref()
                .is_none_or(|old| old.sequence < result.sequence)
            && result.explorer.controller == packet.controller
            && result.revealed.is_some()
        {
            let correct_outcome = match result.destination {
                Some(Zone::Hand) => {
                    !result.counter_added
                        && result.result.is_some_and(|hand| {
                            exact(after, hand).is_some_and(|row| row.zone == Zone::Hand)
                                || after.players[packet.controller.index()].hand_count
                                    > before.players[packet.controller.index()].hand_count
                        })
                }
                Some(Zone::Library | Zone::Graveyard) => result.counter_added,
                _ => false,
            };
            if correct_outcome
                && source_is(packet, JADELIGHT)
                && packet.kind == (StackKind::TriggeredAbility { ability: 0 })
                && packet
                    .source_identity()
                    .is_some_and(|(source, _)| source == result.explorer.object)
            {
                if let Some((previous, sequence)) = self.explore
                    && previous == result.explorer.object
                    && sequence.checked_add(1) == Some(result.sequence)
                {
                    self.note(
                        coverage,
                        EXPLORE,
                        json!({
                            "explorer": previous, "packet": packet.id, "first": sequence,
                            "second": result.sequence, "destination": result.destination,
                        }),
                    );
                }
                self.explore = Some((result.explorer.object, result.sequence));
            }
            if correct_outcome
                && source_is(packet, ENTER)
                && packet
                    .targets
                    .iter()
                    .any(|target| target.target == Target::Card(result.explorer.object.card))
                && finished(before, after, action).is_some_and(|done| done.id == packet.id)
            {
                self.extra_land
                    .insert(packet.controller, (before.turn, packet.id));
            }
        }
        if let Action::PlayLand { card } = action
            && let Some(land) = object(after, *card).filter(|row| row.zone == Zone::Battlefield)
        {
            let plays = self
                .land_plays
                .entry(before.viewer)
                .or_insert((before.turn, 0));
            if plays.0 != before.turn {
                *plays = (before.turn, 0);
            }
            plays.1 += 1;
            if plays.1 == 2
                && let Some(&(turn, packet)) = self.extra_land.get(&before.viewer)
                && turn == before.turn
            {
                self.note(
                    coverage,
                    EXPLORE,
                    json!({
                        "spell": packet, "second_land": land.reference, "turn": turn,
                    }),
                );
            }
        }
    }

    fn record_triggers(&mut self, before: &Observation, after: &Observation, action: &Action) {
        if matches!(action, Action::FinishAttackers) {
            let attackers = before
                .attack_declarations
                .iter()
                .filter_map(|attack| {
                    let row = object(before, attack.card)?;
                    let keywords = row.keywords.intersection(ATTACK_KEYWORDS);
                    (row.controller == before.viewer && keywords != Keywords::NONE)
                        .then_some((row.reference, keywords))
                })
                .collect();
            self.declarations
                .insert(before.viewer, (before.turn, attackers));
        }
        for packet in packets(after).filter(|new| packets(before).all(|old| old.id != new.id)) {
            let Some((source, card)) = packet.source_identity() else {
                continue;
            };
            if !matches!(packet.kind, StackKind::TriggeredAbility { .. }) {
                continue;
            }
            if card.name() == JOURNEY_FRONT
                && let Some(host) = exact(before, source).and_then(|aura| aura.attached_to)
                && let Some(dead) = object(after, host.card)
                    .filter(|row| row.zone == Zone::Graveyard && row.reference != host)
                && packet
                    .event_object
                    .as_ref()
                    .is_some_and(|row| row.object == host || row.object == dead.reference)
            {
                self.dead_hosts.insert(packet.id, (host, dead.reference));
            }
        }
    }

    fn record_costs(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        match action {
            Action::ChooseBeholdCost { object: revealed } => {
                if let Some(packet) = &before.announcing
                    && (source_is(packet, SILVERGILL) || source_is(packet, MIGRATION))
                    && let Some((source, _)) = packet.source_identity()
                    && before
                        .behold_cost
                        .as_ref()
                        .is_some_and(|cost| cost.candidates.contains(revealed))
                    && source.card != revealed.card
                    && exact(before, *revealed).is_some_and(|row| row.zone == Zone::Hand)
                    && after.known_hand.contains(revealed)
                {
                    self.reveals.insert(packet.id, *revealed);
                }
            }
            Action::ChooseSearch { card } | Action::ChooseSearchBattlefield { card } => {
                if let Some(packet) = &before.resolving
                    && source_is(packet, MIGRATION)
                    && let Some(search) =
                        before.search_choice.as_ref().filter(|search| search.tapped)
                    && let Some(row) = search
                        .cards
                        .iter()
                        .find(|row| row.id == *card && row.zone == Zone::Library)
                {
                    self.searched.insert(packet.id, row.reference);
                }
            }
            Action::ActivateMana {
                card, production, ..
            } => {
                let Some(source) = object(before, *card).filter(|row| {
                    row.zone == Zone::Battlefield
                        && row.is_token()
                        && row.has_subtype("Treasure")
                        && row.controller == before.viewer
                        && !row.tapped
                }) else {
                    return;
                };
                let Some((packet, producer)) = self.treasures.remove(&source.reference) else {
                    return;
                };
                let player = before.viewer.index();
                let mana_before = before.players[player].mana;
                let mana_after = after.players[player].mana;
                if production[..5].contains(&1)
                    && production.iter().sum::<u32>() == 1
                    && exact(after, source.reference).is_none()
                    && (mana_before
                        .iter()
                        .zip(production)
                        .map(|(old, added)| old + added)
                        .eq(mana_after)
                        || after.stack.iter().any(|spell| {
                            spell.controller == before.viewer
                                && spell.cast.is_some_and(|cast| cast.treasure_mana_units > 0)
                                && before.stack.iter().all(|old| old.id != spell.id)
                        }))
                {
                    self.note(coverage, TREASURE, json!({
                        "created_by": packet, "producer": producer, "treasure": source.reference,
                        "mana": production,
                    }));
                }
            }
            _ => {}
        }
    }
}

impl Mechanics for RivalsMechanics {
    fn preferred_action(&self, before: &Observation, actions: &[Action]) -> Option<usize> {
        let missing = |event| !self.events.contains(event);
        let own = || controlled(before, before.viewer);
        let preferred = actions.iter().position(|action| match action {
            Action::AnnounceCast { card } | Action::Cast { card, .. } => object(before, *card)
                .is_some_and(|row| match row.name {
                    "Skymarcher Aspirant" | "Radiant Destiny" | "Tendershoot Dryad" => {
                        missing(ASCEND)
                    }
                    JADELIGHT => missing(EXPLORE),
                    ENTER => {
                        missing(EXPLORE)
                            && after_first_land_play(
                                self.land_plays.get(&before.viewer),
                                before.turn,
                            )
                            && before.objects.iter().any(|card| {
                                card.zone == Zone::Hand
                                    && card.owner == before.viewer
                                    && card.card.is_land()
                            })
                    }
                    REAVER => {
                        missing(RAID) && before.players[before.viewer.index()].attacked_this_turn
                    }
                    DEATHSPITTER => missing(ENRAGE),
                    METTLE => missing(PATH) && !own().any(|row| row.name == METTLE),
                    VAULT => missing(STORM) && !own().any(|row| row.name == VAULT),
                    JOURNEY_FRONT => {
                        missing(JOURNEY) && !own().any(|row| row.name == JOURNEY_FRONT)
                    }
                    SILVERGILL | MIGRATION => missing(REVEAL),
                    _ => false,
                }),
            Action::ChooseBeholdCost { .. } if missing(REVEAL) => {
                before.announcing.as_ref().is_some_and(|packet| {
                    source_is(packet, SILVERGILL) || source_is(packet, MIGRATION)
                })
            }
            Action::ChooseTarget {
                target: Target::Player(player),
            } => {
                *player == before.viewer.other()
                    && before
                        .announcing
                        .as_ref()
                        .is_some_and(|packet| source_is(packet, DEATHSPITTER))
            }
            Action::ChooseTarget {
                target: Target::Card(card),
            } => before.announcing.as_ref().is_some_and(|packet| {
                object(before, *card).is_some_and(|target| {
                    (missing(ENRAGE)
                        && target.controller == before.viewer
                        && target.name == DEATHSPITTER
                        && (source_is(packet, "Reckless Rage")
                            || source_is(packet, "Tilonalli's Crown")))
                        || (missing(JOURNEY)
                            && source_is(packet, JOURNEY_FRONT)
                            && !target.is_token()
                            && matches!(
                                target.name,
                                "Dusk Legion Zealot" | "Jungleborn Pioneer" | "Ravenous Chupacabra"
                            ))
                })
            }),
            Action::Attack { card } if missing(PATH) && own().any(|row| row.name == METTLE) => {
                object(before, *card).is_some_and(|row| row.keywords.intersects(ATTACK_KEYWORDS))
            }
            Action::ActivateMana { card, .. }
                if missing(TREASURE) && before.announcing.is_some() =>
            {
                object(before, *card).is_some_and(|row| self.treasures.contains_key(&row.reference))
            }
            _ => false,
        });
        if preferred.is_some() || before.decision != "priority" {
            return preferred;
        }

        let reaver_can_wait = missing(RAID)
            && before.active == before.viewer
            && before.step == Step::Main1
            && own().any(|row| {
                row.kinds & 1 != 0
                    && !row.tapped
                    && !row.phased_out
                    && !row.keywords.contains(Keywords::DEFENDER)
                    && (!row.summoning_sick || row.keywords.contains(Keywords::HASTE))
            });
        let preserve_firebrand = missing(PATH) && own().any(|row| row.name == METTLE);
        if !reaver_can_wait && !preserve_firebrand {
            return None;
        }
        let default = policy::smoke_index_from_observation(before, actions);
        let action = actions.get(default)?;

        // Attack first so the same Reaver can be paid for at its Raid rate.
        if reaver_can_wait
            && matches!(action, Action::AnnounceCast { card } | Action::Cast { card, .. }
                if object(before, *card).is_some_and(|row| row.name == REAVER))
        {
            return actions.iter().position(|action| *action == Action::Pass);
        }

        // Firebrand's haste supplies a qualifying attacker the turn it enters.
        // Keep it available while this Path is front face up.
        let spends_firebrand = |action: &Action| {
            if matches!(action, Action::Activate { target: Some(Target::Player(player)), .. }
                if *player == before.viewer.other() && before.players[player.index()].life == 1)
            {
                return false;
            }
            matches!(action,
                Action::Activate { card, .. }
                | Action::BeginActivate { card, .. }
                | Action::AnnounceActivate { card, .. }
                if object(before, *card).is_some_and(|row| row.name == "Fanatical Firebrand"))
        };
        if preserve_firebrand && spends_firebrand(action) {
            let (indices, eligible): (Vec<_>, Vec<_>) = actions
                .iter()
                .enumerate()
                .filter(|(_, action)| !spends_firebrand(action))
                .map(|(index, action)| (index, action.clone()))
                .unzip();
            return indices
                .get(policy::smoke_index_from_observation(before, &eligible))
                .copied();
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
        self.record_ascend(coverage, before, after);
        self.record_explore(coverage, before, after, action);
        self.record_triggers(before, after, action);
        self.record_costs(coverage, before, after, action);
        let Some(packet) = finished(before, after, action) else {
            return;
        };
        let Some((source, card)) = packet.source_identity() else {
            return;
        };
        let controller = packet.controller;
        let own = controller.index();
        let opposing = controller.other().index();
        if matches!(packet.kind, StackKind::TriggeredAbility { .. }) {
            let tokens: Vec<_> = controlled(after, controller)
                .filter(|row| {
                    row.is_token()
                        && row.has_subtype("Treasure")
                        && exact(before, row.reference).is_none()
                })
                .map(|row| row.reference)
                .collect();
            if tokens.len() == 1
                && matches!(
                    card.name(),
                    VAULT | "Sailor of Means" | "Gleaming Barrier" | "Pitiless Plunderer"
                )
            {
                self.treasures.insert(tokens[0], (packet.id, source));
                if card.name() == VAULT
                    && let Some(hit) = packet.damage_event.filter(|hit| {
                        hit.combat && hit.player == controller.other() && hit.amount > 0
                    })
                {
                    let dealers = packet
                        .event_object
                        .as_ref()
                        .and_then(|event| event.semantic_objects.as_deref());
                    let details = json!({
                        "source": source, "packet": packet.id, "damage": hit,
                        "dealers": dealers, "treasure": tokens[0],
                    });
                    if dealers.is_some_and(|rows| rows.len() > 1) {
                        self.note(
                            coverage,
                            "Storm the Vault grouped multiple combat dealers",
                            details.clone(),
                        );
                    }
                    self.note(coverage, STORM, details);
                }
            }
        }
        match (card.name(), packet.kind) {
            (REAVER, StackKind::Spell)
                if !packet.is_copy
                    && before.players[own].attacked_this_turn
                    && packet.mana_value() == 4
                    && packet
                        .cast
                        .is_some_and(|cast| cast.mana_spent() == 3 && cast.payment[1] > 0) =>
            {
                if let Some(entrant) = returned(after, source, controller) {
                    self.note(
                        coverage,
                        RAID,
                        json!({"cast": packet.id, "entrant": entrant.reference, "paid": 3}),
                    );
                }
            }
            (DEATHSPITTER, StackKind::TriggeredAbility { .. }) => {
                if let Some(hit) = packet
                    .damage_received
                    .as_ref()
                    .filter(|hit| hit.recipient == source && hit.amount > 0)
                    && packet
                        .targets
                        .iter()
                        .any(|target| target.target == Target::Player(controller.other()))
                    && before.players[opposing].life - after.players[opposing].life == 2
                {
                    self.note(
                        coverage,
                        ENRAGE,
                        json!({
                            "source": source, "packet": packet.id, "hit": hit.amount, "damage": 2,
                        }),
                    );
                }
            }
            (METTLE, StackKind::TriggeredAbility { .. }) => {
                if let Some((turn, attackers)) = self.declarations.get(&controller)
                    && *turn == before.turn
                    && attackers.len() >= 2
                    && let Some(old_face) = exact(before, source).and_then(|row| row.face.as_ref())
                    && let Some(new_face) = exact(after, source).and_then(|row| row.face.as_ref())
                    && !old_face.back
                    && new_face.back
                    && old_face.transforms.checked_add(1) == Some(new_face.transforms)
                {
                    let details =
                        json!({"source": source, "packet": packet.id, "attackers": attackers});
                    let mixed = attackers.iter().enumerate().any(|(i, (_, first))| {
                        attackers[i + 1..]
                            .iter()
                            .any(|(_, second)| !first.intersects(*second))
                    });
                    self.note(coverage, PATH, details.clone());
                    if mixed {
                        self.note(coverage, "Path qualified with different keywords", details);
                    }
                }
            }
            (JOURNEY_FRONT, StackKind::TriggeredAbility { .. }) => {
                if let Some((host, dead)) = self.dead_hosts.remove(&packet.id)
                    && let Some(host_now) = returned(after, dead, controller)
                    && let Some(land) = returned(after, source, controller)
                    && land.face.as_ref().is_some_and(|face| face.back)
                {
                    self.note(
                        coverage,
                        JOURNEY,
                        json!({
                            "packet": packet.id, "attached_to": host, "graveyard": dead,
                            "host_returned": host_now.reference, "aura_departed": source,
                            "land_returned": land.reference,
                        }),
                    );
                }
            }
            (SILVERGILL | MIGRATION, StackKind::Spell)
                if !packet.is_copy && packet.cast.is_some_and(|cast| cast.mana_spent() == 2) =>
            {
                if let Some(revealed) = self.reveals.remove(&packet.id) {
                    if card.name() == SILVERGILL {
                        if let Some(entrant) = returned(after, source, controller) {
                            self.revealed_draws.insert(entrant.reference, revealed);
                        }
                    } else if let Some(chosen) = self.searched.remove(&packet.id)
                        && let Some(entered) = returned(after, chosen, controller)
                            .filter(|row| row.tapped && row.card.is_land())
                    {
                        let details = json!({
                            "cast": packet.id, "revealed": revealed, "paid": 2, "basic_entered": entered.reference,
                        });
                        self.note(coverage, REVEAL, details.clone());
                        self.note(
                            coverage,
                            "Thunderherd Migration revealed and found a tapped basic",
                            details,
                        );
                    }
                }
            }
            (SILVERGILL, StackKind::TriggeredAbility { .. }) => {
                if let Some(revealed) = self.revealed_draws.remove(&source)
                    && after.players[own].hand_count == before.players[own].hand_count + 1
                    && after.players[own].library_count + 1 == before.players[own].library_count
                {
                    let details = json!({
                        "entrant": source, "revealed": revealed, "paid": 2, "draw_packet": packet.id,
                    });
                    self.note(coverage, REVEAL, details.clone());
                    self.note(
                        coverage,
                        "Silvergill Adept revealed and drew a card",
                        details,
                    );
                }
            }
            _ => {}
        }
    }

    fn receipts(&self) -> Option<&[Value]> {
        Some(&self.receipts)
    }
}

fn after_first_land_play(plays: Option<&(u32, usize)>, turn: u32) -> bool {
    plays.is_some_and(|(last_turn, count)| *last_turn == turn && *count == 1)
}

#[test]
fn rivals_of_ixalan_complete_games_exercise_exact_rules_interactions() {
    let members = members(SET, MEMBER_COUNT);
    let workload: Workload = serde_json::from_str(DECKS).unwrap();
    assert_eq!(workload.pairings.len(), 8);
    let mut coverage = WorkloadCoverage::default();
    for pair in 0..workload.pairings.len() {
        run_pair::<RivalsMechanics>("rix", &workload, &members, pair, &mut coverage);
    }
    assert_eq!(coverage.games, 32);
    assert_eq!(coverage.cast_colors, 31);
    assert!(coverage.private_branches > 0);
    for event in [
        ASCEND, EXPLORE, RAID, ENRAGE, PATH, STORM, TREASURE, JOURNEY, REVEAL,
    ] {
        assert!(
            coverage.events.contains_key(event),
            "RIX games did not exercise {event}; witnessed {:?}",
            coverage.events
        );
    }
}

#[test]
fn every_rivals_of_ixalan_identity_is_playable() {
    for (name, oracle) in members(SET, MEMBER_COUNT) {
        let card = Card::from_name(&name).unwrap_or_else(|| panic!("missing {name}"));
        assert_eq!(card.info().oracle_id, Some(oracle.as_str()));
        assert!(card.is_supported(), "gated {name}");
    }
}
