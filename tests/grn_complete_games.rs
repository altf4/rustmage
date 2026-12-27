//! Constructed Guilds of Ravnica games with exact, observed mechanic receipts.
use rustmage::*;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

#[path = "support/complete_games.rs"]
mod complete_games;
use complete_games::*;

const SET: &str = include_str!("../data/sets/grn.json");
const DECKS: &str = include_str!("../data/decks/grn-set-only.json");
const MEMBER_COUNT: usize = 268;

const SURVEIL: &str = "A private surveil placed an exact card in the graveyard";
const ENLARGED_SURVEIL: &str =
    "Enhanced Surveillance increased a look before card identities were revealed";
const LIBRARY_ARRIVAL: &str = "Narcomoeba returned after its exact library-to-graveyard arrival";
const JUMP_START: &str = "A spell paid its printed jump-start cost and later went to exile";
const MENTOR: &str = "Mentor placed a counter on a weaker attacking ally";
const CONVOKE: &str = "A creature actually tapped to help pay a Convoke spell";
const UNDERGROWTH: &str = "Kraul Foragers gained life equal to the actual graveyard creature count";
const SPLIT: &str = "One declared half of a split card was paid and put onto the stack";
const DRAW_REPLACEMENT: &str = "Underrealm Lich put a looked-at card in hand without drawing";

#[derive(Default)]
struct GrnMechanics {
    events: BTreeSet<&'static str>,
    receipts: Vec<Value>,
    jump_start: BTreeMap<CardId, (ObjectRef, Option<u64>)>,
}

fn object(view: &Observation, id: CardId) -> Option<&ObjectView> {
    view.objects.iter().find(|candidate| candidate.id == id)
}

fn exact(view: &Observation, reference: ObjectRef) -> Option<&ObjectView> {
    object(view, reference.card).filter(|candidate| candidate.reference == reference)
}

fn cast_card(action: &Action) -> Option<CardId> {
    match action {
        Action::Cast { card, .. }
        | Action::AnnounceCast { card }
        | Action::BeginCast { card, .. } => Some(*card),
        _ => None,
    }
}

fn packet_finishing<'a>(
    before: &'a Observation,
    after: &Observation,
    action: &Action,
) -> Option<&'a SpellView> {
    before.resolving.as_ref().or_else(|| {
        let top = before.stack.last()?;
        (matches!(action, Action::Pass) && after.stack.iter().all(|item| item.id != top.id))
            .then_some(top)
    })
}

fn has_mentor(card: Card) -> bool {
    matches!(
        card.name(),
        "Boros Challenger"
            | "Goblin Banneret"
            | "Legion Warboss"
            | "Sunhome Stalwart"
            | "Tajic, Legion's Edge"
            | "Aurelia, Exemplar of Justice"
    )
}

impl GrnMechanics {
    fn note(&mut self, coverage: &mut Coverage, event: &'static str, details: Value) {
        self.events.insert(event);
        self.receipts
            .push(json!({ "event": event, "details": details }));
        coverage.note(event);
    }
}

impl Mechanics for GrnMechanics {
    fn preferred_action(&self, before: &Observation, actions: &[Action]) -> Option<usize> {
        let preferred = actions.iter().position(|action| match action {
            Action::ChooseOptional { accept: true } => {
                before.surveil_increase.is_some()
                    || before.resolving.as_ref().is_some_and(|packet| {
                        packet
                            .source_identity()
                            .is_some_and(|(_, card)| card.name() == "Narcomoeba")
                    })
            }
            Action::ArrangeLibrary {
                card,
                destination: LibraryDestination::Graveyard,
            } => {
                !self.events.contains(LIBRARY_ARRIVAL)
                    && before.library_choice.as_ref().is_some_and(|choice| {
                        choice.surveil
                            && choice.remaining.iter().any(|object| {
                                object.id == *card && object.card.name() == "Narcomoeba"
                            })
                    })
            }
            Action::AnnounceJumpStart { .. } => !self.events.contains(JUMP_START),
            Action::BeginConvoke | Action::ChooseConvoker { .. } => !self.events.contains(CONVOKE),
            _ => cast_card(action).is_some_and(|card| {
                object(before, card).is_some_and(|card| match card.card.name() {
                    "Enhanced Surveillance" => !self.events.contains(ENLARGED_SURVEIL),
                    "Kraul Foragers" => !self.events.contains(UNDERGROWTH),
                    "Underrealm Lich" => !self.events.contains(DRAW_REPLACEMENT),
                    _ => false,
                })
            }),
        });
        if preferred.is_some() || self.events.contains(ENLARGED_SURVEIL) {
            return preferred;
        }

        // Keep the provider in play until it has increased a private look.
        let defer_shuffle = |action: &Action| match action {
            Action::Activate {
                card, ability: 0, ..
            }
            | Action::BeginActivate {
                card, ability: 0, ..
            }
            | Action::AnnounceActivate {
                card, ability: 0, ..
            } => object(before, *card)
                .is_some_and(|source| source.card.name() == "Enhanced Surveillance"),
            _ => false,
        };
        if !actions.iter().any(defer_shuffle) {
            return None;
        }
        let (indices, candidates): (Vec<_>, Vec<_>) = actions
            .iter()
            .enumerate()
            .filter(|(_, action)| !defer_shuffle(action))
            .map(|(index, action)| (index, action.clone()))
            .unzip();
        assert!(!candidates.is_empty());
        Some(indices[policy::smoke_index_from_observation(before, &candidates)])
    }

    fn record(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        if let Action::AnnounceJumpStart { object, .. } = action {
            assert_eq!(exact(before, *object).unwrap().zone, Zone::Graveyard);
            self.jump_start.insert(object.card, (*object, None));
        }
        let mut completed_jump_starts = Vec::new();
        for (&id, (graveyard, paid_packet)) in &mut self.jump_start {
            if let Some(spell) = after.stack.iter().find(|spell| {
                spell
                    .source_identity()
                    .is_some_and(|(object, _)| object.card == id)
                    && spell
                        .cast
                        .is_some_and(|cast| cast.origin == Zone::Graveyard)
                    && !spell.is_copy
            }) {
                *paid_packet = Some(spell.id);
            }
            if let Some(packet) = *paid_packet
                && before
                    .stack
                    .iter()
                    .chain(before.resolving.iter())
                    .any(|spell| spell.id == packet)
                && let Some(exiled) = object(after, id).filter(|object| object.zone == Zone::Exile)
            {
                completed_jump_starts.push((id, *graveyard, packet, exiled.reference));
            }
        }
        for (id, graveyard, packet, exiled) in completed_jump_starts {
            self.jump_start.remove(&id);
            self.note(
                coverage,
                JUMP_START,
                json!({ "graveyard": graveyard, "packet": packet, "exiled": exiled }),
            );
        }

        for spell in &after.stack {
            if let Some(cast) = spell.cast
                && matches!(cast.face, CastFace::SplitLeft | CastFace::SplitRight)
                && cast.physical_card.is_some()
                && cast.payment != [0; 6]
                && !spell.is_copy
                && before.stack.iter().all(|previous| previous.id != spell.id)
            {
                self.note(
                    coverage,
                    SPLIT,
                    json!({ "packet": spell.id, "face": cast.face, "physical": cast.physical_card }),
                );
            }
        }

        if let Action::ChooseOptional { accept: true } = action
            && let Some(offer) = before.surveil_increase
        {
            assert!(before.library_choice.is_none());
            let next_offer = after.surveil_increase.map(|choice| choice.current_look);
            let look = after
                .library_choice
                .as_ref()
                .map(|choice| choice.remaining.len());
            let target = offer.current_look + usize::from(offer.additional_cards);
            if next_offer == Some(target) || look == Some(target) {
                self.note(
                    coverage,
                    ENLARGED_SURVEIL,
                    json!({ "provider": offer.source, "look": target }),
                );
            }
        }

        if let Some(look) = before
            .library_choice
            .as_ref()
            .filter(|choice| choice.surveil)
            && after.library_choice.is_none()
        {
            let final_burial = match action {
                Action::ArrangeLibrary {
                    card,
                    destination: LibraryDestination::Graveyard,
                } => Some(*card),
                _ => None,
            };
            let sent = look
                .graveyard
                .iter()
                .map(|card| card.id)
                .chain(final_burial);
            for id in sent {
                if let Some(card) = object(after, id).filter(|row| row.zone == Zone::Graveyard) {
                    self.note(
                        coverage,
                        SURVEIL,
                        json!({ "owner": card.owner, "card": card.reference }),
                    );
                }
            }
        }

        if matches!(action, Action::PayCosts { .. })
            && let Some(choice) = &before.convoke_choice
        {
            for contributor in &choice.selected {
                let object = contributor.object;
                if exact(before, object).is_some_and(|row| !row.tapped)
                    && exact(after, object).is_some_and(|row| row.tapped)
                {
                    self.note(
                        coverage,
                        CONVOKE,
                        json!({ "contributor": object, "controller": before.viewer }),
                    );
                }
            }
        }

        if let Action::SelectLibrary { card } = action
            && let Some(look) = before.library_selection.as_ref()
            && !look.public
            && look.destination == "hand"
            && look.remainder == "graveyard"
            && look.remaining.len() == 3
            && let Some(selected) = object(after, *card).filter(|row| row.zone == Zone::Hand)
            && let Some(lich) = before.objects.iter().find(|permanent| {
                permanent.zone == Zone::Battlefield
                    && permanent.controller == selected.owner
                    && permanent.card.name() == "Underrealm Lich"
            })
        {
            let owner = selected.owner.index();
            let buried = look
                .remaining
                .iter()
                .filter(|candidate| candidate.id != *card)
                .filter_map(|candidate| object(after, candidate.id))
                .filter(|candidate| candidate.zone == Zone::Graveyard)
                .map(|candidate| candidate.reference)
                .collect::<Vec<_>>();
            if buried.len() == 2
                && before.players[owner].cards_drawn_this_turn
                    == after.players[owner].cards_drawn_this_turn
            {
                self.note(
                    coverage,
                    DRAW_REPLACEMENT,
                    json!({ "lich": lich.reference, "card": selected.reference, "player": selected.owner, "buried": buried }),
                );
            }
        }

        let Some(packet) = packet_finishing(before, after, action) else {
            return;
        };
        let Some((source, definition)) = packet.source_identity() else {
            return;
        };
        if !matches!(packet.kind, StackKind::TriggeredAbility { .. }) {
            return;
        }
        if definition.name() == "Narcomoeba"
            && exact(before, source).is_some_and(|row| row.zone == Zone::Graveyard)
            && let Some(entrant) =
                object(after, source.card).filter(|row| row.zone == Zone::Battlefield)
        {
            self.note(
                coverage,
                LIBRARY_ARRIVAL,
                json!({ "packet": packet.id, "graveyard": source, "entrant": entrant.reference }),
            );
        }
        if has_mentor(definition)
            && let Some(Target::Card(id)) = packet.targets.first().map(|target| target.target)
            && before.attackers.contains(&id)
            && let Some(old) = object(before, id)
            && old.controller == packet.controller
            && let Some(mentor) = exact(before, source)
            && mentor.zone == Zone::Battlefield
            && mentor.power > old.power
            && let Some(new) = exact(after, old.reference)
            && new.counters.plus_one == old.counters.plus_one + 1
        {
            self.note(
                coverage,
                MENTOR,
                json!({ "source": source, "source_power": mentor.power, "attacker": new.reference, "attacker_power": old.power }),
            );
        }
        if definition.name() == "Kraul Foragers" {
            let player = packet.controller;
            let count = before
                .objects
                .iter()
                .filter(|row| {
                    row.zone == Zone::Graveyard && row.owner == player && row.kinds & 1 != 0
                })
                .count() as i128;
            if count > 0
                && after.players[player.index()].life == before.players[player.index()].life + count
            {
                self.note(
                    coverage,
                    UNDERGROWTH,
                    json!({ "source": source, "creatures": count }),
                );
            }
        }
    }

    fn receipts(&self) -> Option<&[Value]> {
        Some(&self.receipts)
    }
}

#[test]
fn guilds_of_ravnica_complete_games_exercise_five_guilds_and_set_interactions() {
    let members = members(SET, MEMBER_COUNT);
    let workload: Workload = serde_json::from_str(DECKS).unwrap();
    assert_eq!(workload.pairings.len(), 8);
    let mut coverage = WorkloadCoverage::default();
    for pair in 0..workload.pairings.len() {
        run_pair::<GrnMechanics>("grn", &workload, &members, pair, &mut coverage);
    }
    assert_eq!(coverage.games, 32);
    assert_eq!(coverage.cast_colors, 31);
    assert!(coverage.private_branches > 0);
    for event in [
        SURVEIL,
        ENLARGED_SURVEIL,
        LIBRARY_ARRIVAL,
        JUMP_START,
        MENTOR,
        CONVOKE,
        UNDERGROWTH,
        SPLIT,
        DRAW_REPLACEMENT,
    ] {
        assert!(
            coverage.events.contains_key(event),
            "GRN games did not exercise {event}"
        );
    }
}

#[test]
fn every_guilds_of_ravnica_identity_is_playable() {
    for (name, oracle) in members(SET, MEMBER_COUNT) {
        let card = Card::from_name(&name).unwrap_or_else(|| panic!("missing {name}"));
        assert_eq!(card.info().oracle_id, Some(oracle.as_str()));
        assert!(card.is_supported(), "gated {name}");
    }
}
