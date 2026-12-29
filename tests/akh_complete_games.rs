//! Causal gameplay receipts from complete games using Amonkhet cards.
use rustmage::*;
use rustmage_core::cards::{CounterKind, Instruction, TargetZone, TriggerCondition};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

#[path = "support/complete_games.rs"]
mod complete_games;
use complete_games::*;

const SET: &str = include_str!("../data/sets/akh.json");
const DECKS: &str = include_str!("../data/decks/akh-set-only.json");
const CARD_COUNT: usize = 272;
const EXERT: &str = "A chosen attack exertion committed its exact untap obligation";
const EMBALM: &str = "An exiled card produced a white Zombie copy with no mana cost";
const AFTERMATH: &str = "A paid graveyard split spell left the stack for exile";
const TRIAL: &str = "A Cartouche arrival returned an exact Trial to its owner's hand";
const BRICK: &str = "A paid activation placed a brick counter on its exact artifact";
const MINUS_COUNTER: &str = "A live creature received a minus-one counter";
const SPLIT_FRONT: &str = "The left face of a split card was cast from hand";
const FREE_PRICE: &str = "A committed spell used an exact As Foretold provider";
const NAMED_ENTRY: &str = "Gideon's Intervention entered with a public chosen name";
const PAID_DISCARD: &str = "A noncycling discard produced a real discard benefit";
const ZOMBIE_BLOCK: &str = "A committed block recorded the exact creature engaged by a Zombie";
const CYCLING: &str = "A paid cycling activation discarded a card and drew another";

#[derive(Default)]
struct AmonkhetMechanics {
    events: BTreeSet<&'static str>,
    receipts: Vec<Value>,
    chosen_exertions: BTreeSet<(u32, Player, ObjectRef)>,
    paid_graveyard_activations: BTreeMap<u64, ObjectRef>,
    paid_cycling: BTreeMap<u64, ObjectRef>,
}

fn object(view: &Observation, id: CardId) -> Option<&ObjectView> {
    view.objects.iter().find(|row| row.id == id)
}

fn exact(view: &Observation, reference: ObjectRef) -> Option<&ObjectView> {
    object(view, reference.card).filter(|row| row.reference == reference)
}

fn finished<'a>(
    before: &'a Observation,
    after: &Observation,
    action: &Action,
) -> Option<&'a SpellView> {
    let packet = if let Some(packet) = &before.resolving {
        packet
    } else if matches!(action, Action::Pass) {
        before.stack.last()?
    } else {
        return None;
    };
    (after
        .resolving
        .as_ref()
        .is_none_or(|still| still.id != packet.id)
        && after.stack.iter().all(|still| still.id != packet.id))
    .then_some(packet)
}

impl AmonkhetMechanics {
    fn record_additional(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        if let Some(card) = after.objects.iter().find(|row| {
            row.zone == Zone::Battlefield
                && matches!(
                    row.name(),
                    "Edifice of Authority" | "Oracle's Vault" | "Pyramid of the Pantheon"
                )
                && exact(before, row.reference).is_some_and(|old| {
                    row.counters.get(CounterKind::Brick) > old.counters.get(CounterKind::Brick)
                })
        }) {
            self.note(
                coverage,
                BRICK,
                json!({"artifact":card.reference,"count":card.counters.get(CounterKind::Brick)}),
            );
        }
        if let Some(card) = after.objects.iter().find(|row| {
            row.zone == Zone::Battlefield
                && row.kinds & 1 != 0
                && exact(before, row.reference)
                    .is_some_and(|old| row.counters.minus_one > old.counters.minus_one)
        }) {
            self.note(
                coverage,
                MINUS_COUNTER,
                json!({"creature":card.reference,"count":card.counters.minus_one}),
            );
        }
        if let Some(packet) = after.stack.iter().find(|packet| {
            packet.kind == StackKind::Spell
                && !packet.is_copy
                && packet.cast.is_some_and(|cast| {
                    cast.face == CastFace::SplitLeft && cast.origin == Zone::Hand
                })
                && !before.stack.iter().any(|old| old.id == packet.id)
        }) && let Some((source, face)) = packet.source_identity()
        {
            self.note(
                coverage,
                SPLIT_FRONT,
                json!({"source":source,"face":face.name(),"packet":packet.id}),
            );
        }
        if let Some(&source) = after.used_free_hand_permissions.iter().find(|&&source| {
            !before.used_free_hand_permissions.contains(&source)
                && exact(before, source).is_some_and(|row| row.name() == "As Foretold")
        }) {
            self.note(
                coverage,
                FREE_PRICE,
                json!({"provider":source,"turn":after.turn}),
            );
        }
        if let Action::ChooseEntryValue {
            value: EntryChoiceValue::CardName(name),
        } = action
            && let Some(entry) = before.entry_value.as_ref()
            && entry.card.name() == "Gideon's Intervention"
            && let Some(row) = object(after, entry.object.card)
            && row.zone == Zone::Battlefield
            && row.entry_choice == Some(EntryChoiceValue::CardName(*name))
        {
            self.note(
                coverage,
                NAMED_ENTRY,
                json!({"source":row.reference,"name":name}),
            );
        }
        if let Some(&object) = after
            .zombie_block_opponents_this_turn
            .iter()
            .find(|object| !before.zombie_block_opponents_this_turn.contains(object))
        {
            self.note(
                coverage,
                ZOMBIE_BLOCK,
                json!({"combatant":object,"turn":after.turn}),
            );
        }
        let Some(packet) = finished(before, after, action) else {
            return;
        };
        let (StackKind::TriggeredAbility { ability }, Some((source, definition))) =
            (packet.kind, packet.source_identity())
        else {
            return;
        };
        if definition
            .triggers()
            .get(usize::from(ability))
            .is_some_and(|trigger| {
                trigger.condition.event()
                    == TriggerCondition::enters_you(rustmage_core::cards::EntryPredicate::subtypes(
                        &["Cartouche"],
                    ))
                    && trigger
                        .program
                        .contains(&Instruction::ReturnSourceToHand(TargetZone::Battlefield))
            })
            && let Some(origin) = exact(before, source)
            && origin.zone == Zone::Battlefield
            && match object(after, source.card) {
                Some(row) => row.zone == Zone::Hand && row.reference != source,
                None => {
                    after.players[origin.owner.index()].hand_count
                        > before.players[origin.owner.index()].hand_count
                }
            }
        {
            self.note(coverage, TRIAL, json!({"trial":source,"packet":packet.id}));
        }
        if packet.discard_event.is_some_and(|event| !event.cycling)
            && definition.name() == "Flameblade Adept"
            && let (Some(old), Some(new)) = (exact(before, source), exact(after, source))
            && new.power > old.power
        {
            self.note(
                coverage,
                PAID_DISCARD,
                json!({"adept":source,"packet":packet.id}),
            );
        }
    }

    fn note(&mut self, coverage: &mut Coverage, event: &'static str, details: Value) {
        if self.events.insert(event) {
            coverage.note(event);
            self.receipts.push(json!({"event":event,"details":details}));
        }
    }

    fn record_activation_payment(&mut self, before: &Observation, after: &Observation) {
        let Some(packet) = before
            .announcing
            .as_ref()
            .and_then(|announced| after.stack.iter().find(|packet| packet.id == announced.id))
        else {
            return;
        };
        let (StackKind::ActivatedAbility { ability }, Some((source, definition))) =
            (packet.kind, packet.source_identity())
        else {
            return;
        };
        let activation = definition.activation(ability);
        if let Some(previous) = exact(before, source)
            && let Some(moved) = object(after, source.card)
            && moved.reference != source
        {
            if previous.zone == Zone::Hand && moved.zone == Zone::Graveyard && activation.cycling {
                self.paid_cycling.insert(packet.id, moved.reference);
            }
            if previous.zone == Zone::Graveyard
                && moved.zone == Zone::Exile
                && activation.cost.exile_self
                && activation
                    .program
                    .contains(&Instruction::CreateEmbalmedSourceCopy)
            {
                self.paid_graveyard_activations
                    .insert(packet.id, moved.reference);
            }
        }
    }
}

impl Mechanics for AmonkhetMechanics {
    fn preferred_action(&self, before: &Observation, actions: &[Action]) -> Option<usize> {
        let missing = |event| !self.events.contains(event);
        actions.iter().position(|action| match action {
            Action::ChooseAttackExert { exert: true } => missing(EXERT),
            Action::AnnounceSplit {
                card,
                half: SplitHalf::Right,
                ..
            } if missing(AFTERMATH) => {
                object(before, *card).is_some_and(|row| row.zone == Zone::Graveyard)
            }
            Action::AnnounceSplit {
                card,
                half: SplitHalf::Left,
                ..
            } if missing(SPLIT_FRONT) => {
                object(before, *card).is_some_and(|row| row.zone == Zone::Hand)
            }
            Action::ChooseEntryCopy { object: Some(_) } => before
                .entry_copy
                .as_ref()
                .is_some_and(|choice| choice.card.name() == "Vizier of Many Faces"),
            Action::AnnounceCast { card } | Action::Cast { card, .. }
                if missing(TRIAL) && before.stack.is_empty() =>
            {
                object(before, *card).is_some_and(|row| match row.name() {
                    "Trial of Zeal" | "Trial of Strength" => true,
                    "Cartouche of Zeal" | "Cartouche of Strength" => {
                        before.objects.iter().any(|trial| {
                            trial.zone == Zone::Battlefield
                                && trial.controller == before.viewer
                                && matches!(trial.name(), "Trial of Zeal" | "Trial of Strength")
                        })
                    }
                    _ => false,
                })
            }
            Action::Block { blocker, attacker } if missing(ZOMBIE_BLOCK) => [*blocker, *attacker]
                .into_iter()
                .any(|card| object(before, card).is_some_and(|row| row.has_subtype("Zombie"))),
            Action::AnnounceCounterLimitedZeroCast { .. } => missing(FREE_PRICE),
            Action::AnnounceActivate { card, ability, .. } if before.stack.is_empty() => {
                object(before, *card).is_some_and(|row| {
                    (missing(EMBALM)
                        && row.zone == Zone::Graveyard
                        && row.card.activation(*ability).is_embalm_or_eternalize())
                        || (missing(CYCLING)
                            && row.zone == Zone::Hand
                            && row.card.activation(*ability).cycling)
                        || (missing(BRICK)
                            && *ability == 0
                            && row.zone == Zone::Battlefield
                            && matches!(row.name(), "Edifice of Authority" | "Oracle's Vault"))
                })
            }
            Action::AnnounceMana {
                card, ability: 0, ..
            }
            | Action::ActivateMana {
                card, ability: 0, ..
            } if missing(BRICK) => {
                before.stack.is_empty()
                    && object(before, *card).is_some_and(|row| {
                        row.zone == Zone::Battlefield && row.name() == "Pyramid of the Pantheon"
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
        self.record_additional(coverage, before, after, action);
        if matches!(
            action,
            Action::FinishAttackers | Action::CancelAttackDeclaration | Action::AbortAttackPayment
        ) {
            self.chosen_exertions.clear();
        }
        if matches!(action, Action::ChooseAttackExert { exert: true })
            && let Some(choice) = &before.attack_exert_choice
        {
            self.chosen_exertions
                .insert((before.turn, before.active, choice.attacker));
        }
        if let Some((turn, player, object)) =
            self.chosen_exertions
                .iter()
                .copied()
                .find(|&(turn, player, object)| {
                    turn == after.turn
                        && before
                            .exertions
                            .iter()
                            .flatten()
                            .all(|debt| (debt.player, debt.object) != (player, object))
                        && after
                            .exertions
                            .iter()
                            .flatten()
                            .any(|debt| (debt.player, debt.object) == (player, object))
                        && after.attackers.contains(&object.card)
                })
        {
            self.note(
                coverage,
                EXERT,
                json!({"turn":turn,"player":player,"attacker":object}),
            );
        }
        if matches!(action, Action::PayCosts { .. }) {
            self.record_activation_payment(before, after);
        }
        if let Some(packet) = finished(before, after, action)
            && let Some((source, definition)) = packet.source_identity()
        {
            if packet.kind == StackKind::Spell
                && !packet.is_copy
                && packet.cast.is_some_and(|cast| {
                    cast.face == CastFace::SplitRight && cast.origin == Zone::Graveyard
                })
                && definition.has_aftermath()
                && exact(before, source)
                    .is_some_and(|row| row.zone == Zone::Stack && row.exile_on_exit)
                && object(after, source.card)
                    .is_some_and(|row| row.zone == Zone::Exile && row.reference != source)
            {
                self.note(
                    coverage,
                    AFTERMATH,
                    json!({"source":source,"face":definition.name(),"packet":packet.id}),
                );
            }
            if matches!(packet.kind, StackKind::ActivatedAbility { .. }) {
                if let Some(exiled) = self.paid_graveyard_activations.remove(&packet.id)
                    && exact(before, exiled).is_some_and(|row| row.zone == Zone::Exile)
                    && let Some(token) = after.objects.iter().find(|row| {
                        row.zone == Zone::Battlefield
                            && row.controller == packet.controller
                            && row.is_token()
                            && row.colors == 1
                            && row.has_subtype("Zombie")
                            && row
                                .copy_recipe
                                .is_some_and(|recipe| recipe.exceptions.embalm)
                            && exact(before, row.reference).is_none()
                    })
                {
                    self.note(
                        coverage,
                        EMBALM,
                        json!({"exiled":exiled,"token":token.reference,"packet":packet.id}),
                    );
                }
                if let Some(discarded) = self.paid_cycling.remove(&packet.id)
                    && after.players[packet.controller.index()].cards_drawn_this_turn
                        > before.players[packet.controller.index()].cards_drawn_this_turn
                {
                    self.note(
                        coverage,
                        CYCLING,
                        json!({"source":source,"discarded":discarded,"packet":packet.id}),
                    );
                }
            }
        }
    }

    fn receipts(&self) -> Option<&[Value]> {
        Some(&self.receipts)
    }
}

#[test]
fn amonkhet_complete_games_exercise_exact_rules_interactions() {
    let members = members(SET, CARD_COUNT);
    let workload: Workload = serde_json::from_str(DECKS).unwrap();
    assert_eq!(workload.pairings.len(), 8);
    let mut coverage = WorkloadCoverage::default();
    for pair in 0..workload.pairings.len() {
        run_pair::<AmonkhetMechanics>("akh", &workload, &members, pair, &mut coverage);
    }
    assert_eq!(coverage.games, 32);
    assert_eq!(coverage.cast_colors, 31);
    assert!(coverage.private_branches > 0);
    for event in [
        EXERT,
        EMBALM,
        AFTERMATH,
        CYCLING,
        TRIAL,
        BRICK,
        MINUS_COUNTER,
        SPLIT_FRONT,
    ] {
        assert!(
            coverage.events.contains_key(event),
            "AKH games did not exercise {event}. Witnessed {:?}",
            coverage.events
        );
    }
}

#[test]
fn every_amonkhet_identity_is_playable() {
    for (name, oracle) in members(SET, CARD_COUNT) {
        let card = Card::from_name(&name).unwrap_or_else(|| panic!("missing {name}"));
        assert_eq!(card.info().oracle_id, Some(oracle.as_str()));
        assert!(card.is_supported(), "gated {name}");
    }
}
