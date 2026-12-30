//! Causal gameplay receipts from complete games using Hour of Devastation cards.
use rustmage::*;
use rustmage_core::cards::{AmountValue, Instruction, PlayerSet, TriggerCondition};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

#[path = "support/complete_games.rs"]
mod complete_games;
use complete_games::*;

const SET: &str = include_str!("../data/sets/hou.json");
const DECKS: &str = include_str!("../data/decks/hou-set-only.json");
const CARD_COUNT: usize = 199;
const AFFLICT: &str = "Afflict caused its defender to lose life before damage";
const EXERT: &str = "A chosen attack exertion committed its exact untap obligation";
const ETERNALIZE: &str = "An exiled card produced a black 4/4 Zombie copy with no mana cost";
const AFTERMATH: &str = "A paid graveyard split spell left the stack for exile";
const CYCLING: &str = "A paid cycling activation discarded a card and drew another";
const DESERT: &str = "An activated Desert spent a physical Desert as its sacrifice cost";

#[derive(Default)]
struct HourMechanics {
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

fn afflict_amount(trigger: &rustmage_core::cards::TriggeredAbility) -> Option<i128> {
    match (trigger.condition, trigger.program) {
        (
            TriggerCondition::SelfBecomesBlocked,
            [Instruction::LoseLife(PlayerSet::EventPlayer, AmountValue::Fixed(amount))],
        ) => Some(i128::from(*amount)),
        _ => None,
    }
}

impl HourMechanics {
    fn note(&mut self, coverage: &mut Coverage, event: &'static str, details: Value) {
        if self.events.insert(event) {
            coverage.note(event);
            self.receipts.push(json!({"event":event,"details":details}));
        }
    }

    fn record_activation_payment(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
    ) {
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
                    .contains(&Instruction::CreateEternalizedSourceCopy)
            {
                self.paid_graveyard_activations
                    .insert(packet.id, moved.reference);
            }
        }
        if definition.has_subtype("Desert")
            && activation.cost.additional.is_some_and(|cost| {
                cost.kind.sacrifices_permanent_as_cost() && cost.filter.subtype == Some("Desert")
            })
            && let Some(selected) = before
                .additional_cost
                .as_ref()
                .and_then(|cost| cost.selected)
            && let Some(paid) = exact(before, selected)
            && paid.zone == Zone::Battlefield
            && paid.controller == packet.controller
            && paid.has_subtype("Desert")
            && object(after, selected.card)
                .is_some_and(|next| next.zone == Zone::Graveyard && next.reference != selected)
        {
            self.note(
                coverage,
                DESERT,
                json!({"source":source,"paid":selected,"packet":packet.id}),
            );
        }
    }
}

impl Mechanics for HourMechanics {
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
            Action::AnnounceActivate { card, ability, .. } if before.stack.is_empty() => {
                object(before, *card).is_some_and(|row| {
                    (missing(ETERNALIZE)
                        && row.zone == Zone::Graveyard
                        && row.card.activation(*ability).is_embalm_or_eternalize())
                        || (missing(DESERT)
                            && row.zone == Zone::Battlefield
                            && row.has_subtype("Desert"))
                        || (missing(CYCLING)
                            && row.zone == Zone::Hand
                            && row.card.activation(*ability).cycling)
                })
            }
            Action::Block { attacker, .. } if missing(AFFLICT) => object(before, *attacker)
                .is_some_and(|row| {
                    row.card
                        .triggers()
                        .iter()
                        .any(|trigger| afflict_amount(trigger).is_some())
                }),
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
            self.record_activation_payment(coverage, before, after);
        }
        if let Some(packet) = finished(before, after, action)
            && let Some((source, definition)) = packet.source_identity()
        {
            if before.step == Step::Blockers
                && let StackKind::TriggeredAbility { ability } = packet.kind
                && let Some(amount) = definition
                    .triggers()
                    .get(usize::from(ability))
                    .and_then(afflict_amount)
                && let Some(attack) = before
                    .attack_declarations
                    .iter()
                    .find(|attack| attack.card == source.card && attack.blocked)
                && let Some(defender) = attack.defender.and_then(|defender| match defender {
                    CombatDefender::Player(player) => Some(player),
                    CombatDefender::Planeswalker(target) => {
                        exact(before, target).map(|row| row.controller)
                    }
                    CombatDefender::Battle(target) => {
                        exact(before, target).and_then(|row| row.battle_protector)
                    }
                })
                && packet.event_player == Some(defender)
                && before.players[defender.index()].life - after.players[defender.index()].life
                    == amount
            {
                self.note(
                    coverage,
                    AFFLICT,
                    json!({"source":source,"defender":defender,"amount":amount,"packet":packet.id}),
                );
            }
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
                            && row.card == definition
                            && row.colors == 4
                            && row.power == 4
                            && row.toughness == 4
                            && row.has_subtype("Zombie")
                            && row
                                .copy_recipe
                                .is_some_and(|recipe| recipe.exceptions.without_mana_cost)
                            && exact(before, row.reference).is_none()
                    })
                {
                    self.note(
                        coverage,
                        ETERNALIZE,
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
fn hour_of_devastation_complete_games_exercise_exact_rules_interactions() {
    let members = members(SET, CARD_COUNT);
    let workload: Workload = serde_json::from_str(DECKS).unwrap();
    assert_eq!(workload.pairings.len(), 8);
    let mut coverage = WorkloadCoverage::default();
    for pair in 0..workload.pairings.len() {
        run_pair::<HourMechanics>("hou", &workload, &members, pair, &mut coverage);
    }
    assert_eq!(coverage.games, 32);
    assert_eq!(coverage.cast_colors, 31);
    assert!(coverage.private_branches > 0);
    for event in [AFFLICT, EXERT, ETERNALIZE, AFTERMATH, CYCLING, DESERT] {
        assert!(
            coverage.events.contains_key(event),
            "HOU games did not exercise {event}. Witnessed {:?}",
            coverage.events
        );
    }
}

#[test]
fn every_hour_of_devastation_identity_is_playable() {
    for (name, oracle) in members(SET, CARD_COUNT) {
        let card = Card::from_name(&name).unwrap_or_else(|| panic!("missing {name}"));
        assert_eq!(card.info().oracle_id, Some(oracle.as_str()));
        assert!(card.is_supported(), "gated {name}");
    }
}
