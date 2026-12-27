//! Played Dominaria decks with causal receipts from the actors' ordinary choices.
use rustmage::*;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

#[path = "support/complete_games.rs"]
mod complete_games;
use complete_games::*;

const SET: &str = include_str!("../data/sets/dom.json");
const DECKS: &str = include_str!("../data/decks/dom-set-only.json");
const MEMBER_COUNT: usize = 265;

const HISTORY: &str = "History of Benalia made the exact vigilant Knight";
const HISTORIC: &str = "Artificer's Assistant completed a private scry from a historic cast";
const SHARD: &str = "Powerstone Shard credited its actual controlled artifact count";
const KICKER: &str = "A paid kicker produced three counters on the arriving creature";
const SLIMEFOOT: &str = "Slimefoot dealt damage and gained life after an exact Saproling death";
const LIGHTNING: &str = "Wizard's Lightning paid the Wizard rate and dealt three damage";
const KARN: &str = "Karn gave the selected card to its owner and marked the other one in exile";
const SCRIPTURES: &str =
    "Phyrexian Scriptures destroyed nonartifact creatures and spared artifacts";

const ASSISTANT: &str = "Artificer's Assistant";
const KARN_NAME: &str = "Karn, Scion of Urza";
const SHARD_NAME: &str = "Powerstone Shard";
const SLIMEFOOT_NAME: &str = "Slimefoot, the Stowaway";
const KNIGHT_TOKEN: Card = Card::from_catalogue_id(5259);
const SAPROLING_TOKEN: Card = Card::from_catalogue_id(6979);

#[derive(Default)]
struct DominariaMechanics {
    events: BTreeSet<&'static str>,
    receipts: Vec<Value>,
    historic_triggers: BTreeMap<u64, (u64, ObjectRef)>,
    saproling_deaths: BTreeMap<u64, ObjectRef>,
    discounted_spells: BTreeMap<u64, ObjectRef>,
    karn_pick: Option<KarnPick>,
}

struct KarnPick {
    packet: u64,
    selected: ObjectRef,
    remaining: ObjectRef,
    chooser: Player,
}

fn object(view: &Observation, id: CardId) -> Option<&ObjectView> {
    view.objects.iter().find(|row| row.id == id)
}

fn exact(view: &Observation, reference: ObjectRef) -> Option<&ObjectView> {
    object(view, reference.card).filter(|row| row.reference == reference)
}

fn next_incarnation(before: ObjectRef, after: ObjectRef) -> bool {
    before.card == after.card && before.generation.checked_add(1) == Some(after.generation)
}

fn named_source(packet: &SpellView, name: &str) -> bool {
    packet
        .source_identity()
        .is_some_and(|(_, card)| card.name() == name)
}

fn battlefield(view: &Observation) -> impl Iterator<Item = &ObjectView> {
    view.objects
        .iter()
        .filter(|row| row.zone == Zone::Battlefield)
}

fn controlled(view: &Observation, controller: Player) -> impl Iterator<Item = &ObjectView> {
    battlefield(view).filter(move |row| row.controller == controller)
}

fn shard(row: &ObjectView) -> bool {
    row.kinds & 16 != 0 && row.name == SHARD_NAME
}

fn own_named(view: &Observation, name: &str) -> bool {
    controlled(view, view.viewer).any(|row| row.card.name() == name)
}

fn historic(row: &ObjectView) -> bool {
    row.kinds & 16 != 0 || row.is_legendary() || row.card.saga_final_chapter().is_some()
}

fn packets(view: &Observation) -> impl Iterator<Item = &SpellView> {
    view.stack.iter().chain(&view.waiting_triggers)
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

impl DominariaMechanics {
    fn note(&mut self, coverage: &mut Coverage, event: &'static str, details: Value) {
        self.events.insert(event);
        coverage.note(event);
        self.receipts
            .push(json!({ "event": event, "details": details }));
    }

    fn record_new_packets(&mut self, before: &Observation, after: &Observation) {
        for packet in packets(after).filter(|new| packets(before).all(|old| old.id != new.id)) {
            if matches!(packet.kind, StackKind::TriggeredAbility { ability: 0 })
                && let Some(subject) = packet.event_object.as_ref()
            {
                if named_source(packet, ASSISTANT)
                    && let Some(spell) = after.stack.iter().find(|spell| {
                        spell.kind == StackKind::Spell
                            && !spell.is_copy
                            && spell
                                .cast
                                .is_some_and(|cast| cast.caster == packet.controller)
                            && spell
                                .source_identity()
                                .is_some_and(|(source, _)| source == subject.object)
                            && exact(after, subject.object).is_some_and(historic)
                    })
                {
                    self.historic_triggers
                        .insert(packet.id, (spell.id, subject.object));
                }
                if named_source(packet, SLIMEFOOT_NAME)
                    && after.players[packet.controller.index()].controlled_creatures_died_this_turn
                        > before.players[packet.controller.index()]
                            .controlled_creatures_died_this_turn
                    && let Some(saproling) = controlled(before, packet.controller).find(|row| {
                        row.is_token()
                            && row.card == SAPROLING_TOKEN
                            && row.has_subtype("Saproling")
                            && (row.reference == subject.object
                                || next_incarnation(row.reference, subject.object))
                            && exact(after, row.reference).is_none()
                    })
                {
                    self.saproling_deaths.insert(packet.id, saproling.reference);
                }
            }
            if packet.kind == StackKind::Spell
                && named_source(packet, "Wizard's Lightning")
                && !packet.is_copy
                && packet
                    .cast
                    .is_some_and(|cast| cast.payment == [0, 0, 0, 1, 0, 0])
                && let Some(wizard) = controlled(before, packet.controller)
                    .find(|row| row.has_subtype("Wizard") && exact(after, row.reference).is_some())
            {
                self.discounted_spells.insert(packet.id, wizard.reference);
            }
        }
    }

    fn record_shard(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        let Action::ActivateMana {
            card, production, ..
        } = action
        else {
            return;
        };
        let player = before.viewer;
        let Some(source) = object(before, *card).filter(|row| {
            row.zone == Zone::Battlefield && row.controller == player && !row.tapped && shard(row)
        }) else {
            return;
        };
        let Some(decoy) = controlled(before, player.other()).find(|row| shard(row)) else {
            return;
        };
        let own: Vec<_> = controlled(before, player)
            .filter(|row| shard(row))
            .map(|row| row.reference)
            .collect();
        let amount = u32::try_from(own.len()).unwrap();
        let expected = [0, 0, 0, 0, 0, amount];
        let old = before.players[player.index()].mana;
        let new = after.players[player.index()].mana;
        if *production == expected
            && old[5].checked_add(amount) == Some(new[5])
            && old[..5] == new[..5]
            && exact(after, source.reference).is_some_and(|row| row.tapped)
            && before.turn == after.turn
            && after.announcing.is_none()
        {
            self.note(
                coverage,
                SHARD,
                json!({
                    "source": source.reference, "owned": own, "excluded": decoy.reference,
                    "credited": expected,
                }),
            );
        }
    }

    fn record_karn(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        let Some(packet) = before
            .resolving
            .as_ref()
            .filter(|p| named_source(p, KARN_NAME))
        else {
            return;
        };
        let Some((source, _)) = packet.source_identity() else {
            return;
        };
        if let Action::SelectLibrary { card } = action
            && matches!(packet.kind, StackKind::ActivatedAbility { ability: 0 })
            && packet.controller.other() == before.viewer
            && let Some(look) = before
                .library_selection
                .as_ref()
                .filter(|look| look.public && look.reveal && look.remaining.len() == 2)
            && let Some(chosen) = look.remaining.iter().find(|row| row.id == *card)
            && let Some(other) = look.remaining.iter().find(|row| row.id != *card)
            && [chosen, other]
                .iter()
                .all(|row| row.owner == packet.controller && row.zone == Zone::Library)
        {
            self.karn_pick = Some(KarnPick {
                packet: packet.id,
                selected: chosen.reference,
                remaining: other.reference,
                chooser: before.viewer,
            });
        }

        if let Some(pick) = &self.karn_pick
            && pick.packet == packet.id
            && let Some(hand) = object(after, pick.selected.card).filter(|row| {
                row.zone == Zone::Hand
                    && row.owner == packet.controller
                    && next_incarnation(pick.selected, row.reference)
                    && after.known_hand.contains(&row.reference)
            })
            && let Some(exile) = object(after, pick.remaining.card).filter(|row| {
                row.zone == Zone::Exile
                    && row.owner == packet.controller
                    && next_incarnation(pick.remaining, row.reference)
                    && row.counters.get(CounterKind::Silver) == 1
            })
        {
            let receipt = json!({
                "source": source, "packet": pick.packet, "chooser": pick.chooser,
                "hand": hand.reference, "exile": exile.reference,
            });
            self.karn_pick = None;
            self.note(coverage, KARN, receipt);
        }
        if let Action::ChooseEffectObject { object: selection } = action
            && matches!(packet.kind, StackKind::ActivatedAbility { ability: 1 })
            && exact(before, *selection).is_some_and(|row| {
                row.zone == Zone::Exile
                    && row.owner == packet.controller
                    && row.counters.get(CounterKind::Silver) == 1
            })
            && let Some(hand) = object(after, selection.card).filter(|row| {
                row.zone == Zone::Hand
                    && row.owner == packet.controller
                    && next_incarnation(*selection, row.reference)
                    && row.counters.get(CounterKind::Silver) == 0
            })
        {
            self.note(
                coverage,
                "Karn returned an exact silver-marked card",
                json!({
                    "source": source, "exile": selection, "hand": hand.reference,
                }),
            );
        }
    }
}

impl Mechanics for DominariaMechanics {
    fn preferred_action(&self, before: &Observation, actions: &[Action]) -> Option<usize> {
        actions.iter().position(|action| match action {
            Action::AnnounceCast { card } | Action::Cast { card, .. } => object(before, *card)
                .is_some_and(|row| match row.card.name() {
                    ASSISTANT => !self.events.contains(HISTORIC),
                    KARN_NAME => !self.events.contains(KARN),
                    SHARD_NAME => !self.events.contains(SHARD),
                    SLIMEFOOT_NAME => !self.events.contains(SLIMEFOOT),
                    "History of Benalia" => !self.events.contains(HISTORY),
                    "Phyrexian Scriptures" => {
                        !self.events.contains(SCRIPTURES)
                            && battlefield(before)
                                .any(|row| row.controller != before.viewer && row.kinds & 1 != 0)
                    }
                    "Wizard's Lightning" => {
                        !self.events.contains(LIGHTNING)
                            && controlled(before, before.viewer)
                                .any(|row| row.has_subtype("Wizard"))
                            && match action {
                                Action::Cast { target, .. } => {
                                    *target == Some(Target::Player(before.viewer.other()))
                                }
                                _ => true,
                            }
                    }
                    _ => {
                        !self.events.contains(HISTORIC)
                            && own_named(before, ASSISTANT)
                            && historic(row)
                            && !matches!(
                                action,
                                Action::Cast {
                                    target: Some(Target::Card(_)),
                                    ..
                                }
                            )
                    }
                }),
            Action::ChooseTarget {
                target: Target::Player(player),
            } => {
                *player == before.viewer.other()
                    && !self.events.contains(LIGHTNING)
                    && before
                        .announcing
                        .as_ref()
                        .is_some_and(|packet| named_source(packet, "Wizard's Lightning"))
            }
            Action::ChooseTarget {
                target: Target::Card(card),
            } => before.announcing.as_ref().is_some_and(|packet| {
                packet.kind == (StackKind::TriggeredAbility { ability: 0 })
                    && named_source(packet, "Phyrexian Scriptures")
                    && object(before, *card).is_some_and(|row| row.controller == before.viewer)
            }),
            Action::ActivateMana {
                card, production, ..
            } => {
                !self.events.contains(SHARD)
                    && before.announcing.is_none()
                    && production[5] > 0
                    && object(before, *card).is_some_and(shard)
                    && controlled(before, before.viewer.other()).any(shard)
            }
            Action::Activate { card, ability, .. }
            | Action::BeginActivate { card, ability, .. }
            | Action::AnnounceActivate { card, ability, .. } => {
                object(before, *card).is_some_and(|row| {
                    (row.card.name() == KARN_NAME && *ability == 0 && !self.events.contains(KARN))
                        || (row.card.name() == "Fungal Plots"
                            && *ability == 1
                            && !self.events.contains(SLIMEFOOT)
                            && own_named(before, SLIMEFOOT_NAME))
                })
            }
            Action::ChooseKicker { pay: true } | Action::ChooseKickerCosts { slots: 1 } => {
                !self.events.contains(KICKER)
                    && before.announcing.as_ref().is_some_and(|packet| {
                        named_source(packet, "Untamed Kavu")
                            || named_source(packet, "Baloth Gorger")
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
        self.record_new_packets(before, after);
        self.record_karn(coverage, before, after, action);
        self.record_shard(coverage, before, after, action);
        let Some(packet) = finished(before, after, action) else {
            return;
        };
        let Some((source, card)) = packet.source_identity() else {
            return;
        };
        let own = packet.controller.index();
        let opposing = packet.controller.other().index();
        match (card.name(), packet.kind) {
            ("History of Benalia", StackKind::TriggeredAbility { ability: 0 | 1 }) => {
                let knights: Vec<_> = controlled(after, packet.controller)
                    .filter(|row| {
                        row.is_token()
                            && row.card == KNIGHT_TOKEN
                            && row.has_subtype("Knight")
                            && row.keywords.contains(Keywords::VIGILANCE)
                            && exact(before, row.reference).is_none()
                    })
                    .map(|row| row.reference)
                    .collect();
                if knights.len() == 1 {
                    self.note(
                        coverage,
                        HISTORY,
                        json!({
                            "source": source, "packet": packet.id, "knight": knights[0],
                        }),
                    );
                }
            }
            ("History of Benalia", StackKind::TriggeredAbility { ability: 2 }) => {
                let mut affected = Vec::new();
                let mut unaffected = Vec::new();
                let mut valid = true;
                for old in battlefield(before).filter(|row| row.kinds & 1 != 0) {
                    let Some(now) = exact(after, old.reference) else {
                        continue;
                    };
                    if old.controller == packet.controller && old.has_subtype("Knight") {
                        valid &= now.power == old.power + 2 && now.toughness == old.toughness + 1;
                        affected.push(old.reference);
                    } else {
                        valid &= now.power == old.power && now.toughness == old.toughness;
                        unaffected.push(old.reference);
                    }
                }
                if valid && !affected.is_empty() && !unaffected.is_empty() {
                    self.note(
                        coverage,
                        "History of Benalia boosted only its own Knight cohort",
                        json!({
                            "source": source, "knights": affected, "others": unaffected,
                        }),
                    );
                }
            }
            (ASSISTANT, StackKind::TriggeredAbility { ability: 0 }) => {
                if let Some((spell, cast_object)) = self.historic_triggers.remove(&packet.id)
                    && let Action::ArrangeLibrary { card, destination } = action
                    && let Some(choice) =
                        before.library_choice.as_ref().filter(|look| !look.surveil)
                    && choice.remaining.iter().any(|row| row.id == *card)
                    && after.library_choice.is_none()
                    && after.players[own].scried_or_surveilled_this_turn
                {
                    // Record the public cause and a completed private choice without
                    // copying the unrevealed card's identity into a receipt.
                    self.note(
                        coverage,
                        HISTORIC,
                        json!({
                            "assistant": source, "trigger": packet.id, "spell": spell,
                            "cast_object": cast_object, "destination": destination,
                        }),
                    );
                }
            }
            (name @ ("Untamed Kavu" | "Baloth Gorger"), StackKind::Spell) => {
                let required = if name == "Untamed Kavu" { 5 } else { 8 };
                if !packet.is_copy
                    && packet.cast.is_some_and(|cast| {
                        cast.kicker == Some(true)
                            && cast.mana_spent() == required
                            && cast.payment[4] > 0
                    })
                    && let Some(entered) = object(after, source.card).filter(|row| {
                        row.zone == Zone::Battlefield
                            && next_incarnation(source, row.reference)
                            && row.counters.get(CounterKind::PlusOne) == 3
                    })
                {
                    self.note(
                        coverage,
                        KICKER,
                        json!({
                            "cast": packet.id, "spell": source, "entrant": entered.reference,
                            "mana": required, "counters": 3,
                        }),
                    );
                }
            }
            (SLIMEFOOT_NAME, StackKind::TriggeredAbility { ability: 0 }) => {
                if let Some(saproling) = self.saproling_deaths.remove(&packet.id)
                    && after.players[own].life == before.players[own].life + 1
                    && after.players[opposing].life == before.players[opposing].life - 1
                {
                    self.note(coverage, SLIMEFOOT, json!({
                        "source": source, "trigger": packet.id, "saproling": saproling, "each": 1,
                    }));
                }
            }
            ("Wizard's Lightning", StackKind::Spell) => {
                if let Some(wizard) = self.discounted_spells.remove(&packet.id)
                    && packet
                        .targets
                        .iter()
                        .any(|target| target.target == Target::Player(packet.controller.other()))
                    && after.players[opposing].life == before.players[opposing].life - 3
                {
                    self.note(
                        coverage,
                        LIGHTNING,
                        json!({
                            "source": source, "spell": packet.id, "wizard": wizard,
                            "recipient": packet.controller.other(), "paid_red": 1, "damage": 3,
                        }),
                    );
                }
            }
            ("Phyrexian Scriptures", StackKind::TriggeredAbility { ability: 1 }) => {
                let struck: Vec<_> = battlefield(before)
                    .filter(|row| {
                        row.kinds & 1 != 0
                            && row.kinds & 16 == 0
                            && !row.keywords.contains(Keywords::INDESTRUCTIBLE)
                    })
                    .collect();
                let spared: Vec<_> = battlefield(before)
                    .filter(|row| row.kinds & 17 == 17)
                    .filter(|row| {
                        exact(after, row.reference).is_some_and(|now| now.zone == Zone::Battlefield)
                    })
                    .map(|row| row.reference)
                    .collect();
                if !struck.is_empty()
                    && !spared.is_empty()
                    && struck.iter().all(|old| {
                        object(after, old.id).map_or(old.is_token(), |row| {
                            next_incarnation(old.reference, row.reference)
                                && matches!(row.zone, Zone::Graveyard | Zone::Outside)
                        })
                    })
                {
                    self.note(
                        coverage,
                        SCRIPTURES,
                        json!({
                            "source": source, "packet": packet.id,
                            "destroyed": struck.iter().map(|row| row.reference).collect::<Vec<_>>(),
                            "spared": spared,
                        }),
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

#[test]
fn dominaria_complete_games_exercise_exact_rules_interactions() {
    let members = members(SET, MEMBER_COUNT);
    let workload: Workload = serde_json::from_str(DECKS).unwrap();
    assert_eq!(workload.pairings.len(), 8);
    let mut coverage = WorkloadCoverage::default();
    for pair in 0..workload.pairings.len() {
        run_pair::<DominariaMechanics>("dom", &workload, &members, pair, &mut coverage);
    }
    assert_eq!(coverage.games, 32);
    assert_eq!(coverage.cast_colors, 31);
    assert!(coverage.private_branches > 0);
    for event in [
        HISTORY, HISTORIC, SHARD, KICKER, SLIMEFOOT, LIGHTNING, KARN, SCRIPTURES,
    ] {
        assert!(
            coverage.events.contains_key(event),
            "DOM games did not exercise {event}"
        );
    }
}

#[test]
fn every_dominaria_identity_is_playable() {
    for (name, oracle) in members(SET, MEMBER_COUNT) {
        let card = Card::from_name(&name).unwrap_or_else(|| panic!("missing {name}"));
        assert_eq!(card.info().oracle_id, Some(oracle.as_str()));
        assert!(card.is_supported(), "gated {name}");
    }
}
