//! Legal Constructed games using only the pinned Innistrad: Crimson Vow membership.
use rustmage::*;
use serde_json::{Value, json};
use std::collections::BTreeSet;

#[path = "support/complete_games.rs"]
mod complete_games;
use complete_games::*;

const BLOOD: &str = "A Blood token was sacrificed with a discard and its ability drew a card";
const TRAINING: &str = "A training trigger added a +1/+1 counter to a declared attacker";
const DISTURB: &str = "A spell cast for disturb entered transformed and attached to its target";
const EXILE: &str = "A disturbed Aura went to exile when its enchanted creature died";
const EXPLOIT: &str = "An exploit ability sacrificed the selected creature and triggered a payoff";
const NIGHT: &str = "The day/night change transformed a bound permanent in place";
const CLEAVE: &str = "A cleaved spell affected an object excluded by its ordinary text";

#[derive(Default)]
struct VowMechanics {
    receipts: Vec<Value>,
    blood_paid: BTreeSet<u64>,
    exploit_payoff: Option<ExploitPayoff>,
    disturbed: BTreeSet<ObjectRef>,
    events: BTreeSet<&'static str>,
}

#[derive(Clone, Copy)]
struct ExploitPayoff {
    exploit_id: u64,
    payoff_id: u64,
    source: ObjectRef,
    victim: ObjectRef,
}

fn visible_triggers(view: &Observation) -> impl Iterator<Item = &SpellView> {
    view.stack
        .iter()
        .chain(&view.waiting_triggers)
        .chain(&view.announcing)
}

fn permanent(view: &Observation, object: ObjectRef) -> Option<&ObjectView> {
    view.objects
        .iter()
        .find(|o| o.reference == object && o.zone == Zone::Battlefield)
}
fn moved_to(view: &Observation, old: ObjectRef, zone: Zone) -> bool {
    view.objects
        .iter()
        .any(|o| o.id == old.card && o.reference != old && o.zone == zone)
}

fn returned_to_hand(before: &Observation, after: &Observation, old: &ObjectView) -> bool {
    if moved_to(after, old.reference, Zone::Hand) {
        return true;
    }
    // An opposing hand is normally private. This spell returns one target and
    // its owner's hand count is public even when the new reference is hidden.
    !old.is_token()
        && old.owner != after.viewer
        && !after.objects.iter().any(|o| o.id == old.id)
        && before.players[old.owner.index()].hand_count.checked_add(1)
            == Some(after.players[old.owner.index()].hand_count)
}

impl VowMechanics {
    fn record_exploit(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        if let Action::Sacrifice { object } = action
            && let Some(packet) = &before.resolving
            && let StackKind::TriggeredAbility { ability } = packet.kind
            && let Some((source, card)) = packet.source_identity()
            && card.info().oracle_keywords.contains(&"Exploit")
            && before
                .effect_choice
                .as_ref()
                .is_some_and(|c| c.kind == EffectChoiceKind::Sacrifice)
            && permanent(before, *object).is_some()
            && permanent(after, *object).is_none()
        {
            // A payoff may be waiting for APNAP ordering or announcing its
            // targets. Keep its exact ID until it is actually put on the stack.
            self.exploit_payoff = visible_triggers(after).find(|next| {
                matches!(next.kind, StackKind::TriggeredAbility { ability: payoff } if payoff != ability)
                    && next.source_identity() == Some((source, card))
                    && !visible_triggers(before).any(|old| old.id == next.id)
            }).map(|next| ExploitPayoff {
                exploit_id: packet.id, payoff_id: next.id, source, victim: *object,
            });
        }
        if let Some(witness) = self.exploit_payoff {
            if after
                .stack
                .iter()
                .any(|packet| packet.id == witness.payoff_id)
            {
                self.note(
                    coverage,
                    EXPLOIT,
                    json!([
                        witness.exploit_id,
                        witness.source,
                        witness.victim,
                        witness.payoff_id
                    ]),
                );
                self.exploit_payoff = None;
            } else if !visible_triggers(after).any(|packet| packet.id == witness.payoff_id) {
                // A targeted payoff can be removed when it has no legal target.
                self.exploit_payoff = None;
            }
        }
    }

    fn note(&mut self, coverage: &mut Coverage, event: &'static str, receipt: Value) {
        coverage.note(event);
        self.events.insert(event);
        self.receipts
            .push(json!({"event":event, "details":receipt}));
    }
}

impl Mechanics for VowMechanics {
    fn preferred_action(&self, v: &Observation, actions: &[Action]) -> Option<usize> {
        if let Some(packet) = v.resolving.as_ref()
            && let Some((source, card)) = packet.source_identity()
            && card.info().oracle_keywords.contains(&"Exploit")
            && v.effect_choice
                .as_ref()
                .is_some_and(|c| c.kind == EffectChoiceKind::Sacrifice)
        {
            return actions
                .iter()
                .enumerate()
                .filter_map(|(index, a)| match a {
                    Action::Sacrifice { object } => permanent(v, *object).map(|o| {
                        (
                            index,
                            (o.name == "Doomed Dissenter", *object != source, -o.power),
                        )
                    }),
                    _ => None,
                })
                .max_by_key(|(_, rank)| *rank)
                .map(|(index, _)| index);
        }
        if !self.events.contains(CLEAVE) {
            if let Some(item) = &v.resolving
                && item
                    .cast
                    .is_some_and(|cast| cast.method == CastMethod::Cleave)
                && item
                    .source_identity()
                    .is_some_and(|(_, card)| card.name() == "Dread Fugue")
                && let Some(i) = actions.iter().position(|action| {
                    let Action::ChooseRevealedDiscard { object } = action else {
                        return false;
                    };
                    v.objects.iter().any(|o| {
                        o.reference == *object
                            && o.zone == Zone::Hand
                            && o.kinds & 2 == 0
                            && o.card.fixed_mana_value() >= 3
                    })
                })
            {
                return Some(i);
            }
            if let Some(item) = &v.announcing
                && item
                    .cast
                    .is_some_and(|cast| cast.method == CastMethod::Cleave)
                && let Some((_, card)) = item.source_identity()
                && let Some(i) = actions.iter().position(|action| match action {
                    Action::ChooseTarget {
                        target: Target::Player(player),
                    } => card.name() == "Dread Fugue" && *player != item.controller,
                    Action::ChooseTarget {
                        target: Target::Card(target),
                    } => v.objects.iter().any(|o| {
                        o.id == *target
                            && o.zone == Zone::Battlefield
                            && o.controller != item.controller
                            && match card.name() {
                                "Parasitic Grasp" => !o.has_subtype("Human"),
                                "Fierce Retribution" => !o.attacking,
                                "Alchemist's Retrieval" => !o.is_token(),
                                _ => false,
                            }
                    }),
                    _ => false,
                })
            {
                return Some(i);
            }
        }
        if v.decision != "priority" || !v.stack.is_empty() {
            return None;
        }
        if let Some(i) = actions
            .iter()
            .position(|a| matches!(a, Action::PlayLand { .. }))
        {
            return Some(i);
        }
        if let Some(i) = actions.iter().position(|a| {
            matches!(
                a,
                Action::AnnounceDisturb { .. } | Action::AnnounceCleave { .. }
            )
        }) {
            return Some(i);
        }
        if !self.events.contains(BLOOD)
            && let Some(i) = actions.iter().position(|action| {
                let Action::AnnounceActivate { card, .. } = action else {
                    return false;
                };
                v.objects
                    .iter()
                    .any(|o| o.id == *card && o.has_subtype("Blood"))
            })
        {
            return Some(i);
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
        self.record_exploit(coverage, before, after, action);
        if before.day_night.is_some() && before.day_night != after.day_night {
            for old in before
                .objects
                .iter()
                .filter(|o| o.zone == Zone::Battlefield)
            {
                if let Some(new) = permanent(after, old.reference)
                    && let (Some(front), Some(back)) = (&old.face, &new.face)
                    && front.physical_card == back.physical_card
                    && front.back != back.back
                    && back.transforms > front.transforms
                    && old
                        .card
                        .info()
                        .oracle_keywords
                        .iter()
                        .any(|kw| matches!(*kw, "Daybound" | "Nightbound"))
                {
                    self.note(
                        coverage,
                        NIGHT,
                        json!([
                            old.reference,
                            old.name,
                            new.name,
                            before.day_night,
                            after.day_night
                        ]),
                    );
                }
            }
        }
        for aura in before
            .objects
            .iter()
            .filter(|o| self.disturbed.contains(&o.reference))
            .collect::<Vec<_>>()
        {
            if let Some(wearer) = aura.attached_to
                && permanent(before, wearer).is_some()
                && moved_to(after, wearer, Zone::Graveyard)
                && moved_to(after, aura.reference, Zone::Exile)
            {
                self.note(coverage, EXILE, json!([aura.reference, wearer]));
            }
        }
        for packet in &after.stack {
            if let StackKind::ActivatedAbility { .. } = packet.kind
                && !before.stack.iter().any(|s| s.id == packet.id)
                && let Some((source, _)) = packet.source_identity()
                && permanent(before, source).is_some_and(|o| o.has_subtype("Blood"))
                && permanent(after, source).is_none()
                && after.players[packet.controller.index()].cards_discarded_this_turn
                    > before.players[packet.controller.index()].cards_discarded_this_turn
            {
                self.blood_paid.insert(packet.id);
            }
        }
        let resolving = before.resolving.as_ref().or_else(|| {
            let packet = before.stack.last()?;
            (matches!(action, Action::Pass) && !after.stack.iter().any(|s| s.id == packet.id))
                .then_some(packet)
        });
        let Some(packet) = resolving else { return };
        let Some((source, card)) = packet.source_identity() else {
            return;
        };
        let controller = packet.controller.index();
        if self.blood_paid.contains(&packet.id)
            && after.players[controller].cards_drawn_this_turn
                > before.players[controller].cards_drawn_this_turn
        {
            self.note(coverage, BLOOD, json!([packet.id, source]));
        }
        if matches!(packet.kind, StackKind::TriggeredAbility { .. }) {
            if card.info().oracle_keywords.contains(&"Training")
                && let Some(old) = permanent(before, source)
                && old.attacking
                && let Some(new) = permanent(after, source)
                && new.counters.get(CounterKind::PlusOne) > old.counters.get(CounterKind::PlusOne)
            {
                self.note(
                    coverage,
                    TRAINING,
                    json!([packet.id, source, old.power, new.power]),
                );
            }
        }
        let Some(cast) = packet.cast else { return };
        if packet.kind != StackKind::Spell || packet.is_copy {
            return;
        }
        if cast.method == CastMethod::Disturb
            && cast.origin == Zone::Graveyard
            && let Some(aura) = after.objects.iter().find(|o| {
                o.id == source.card
                    && o.zone == Zone::Battlefield
                    && o.face.as_ref().is_some_and(|f| f.back)
            })
            && let Some(wearer) = aura.attached_to
            && packet.targets.iter().any(|t| t.object == Some(wearer))
        {
            self.disturbed.insert(aura.reference);
            self.note(
                coverage,
                DISTURB,
                json!([packet.id, source, aura.reference, aura.name, wearer]),
            );
        }
        if cast.method == CastMethod::Cleave {
            let victim = match (card.name(), action) {
                ("Dread Fugue", Action::ChooseRevealedDiscard { object }) => after
                    .objects
                    .iter()
                    .find(|c| {
                        c.id == object.card
                            && c.reference != *object
                            && c.zone == Zone::Graveyard
                            && c.kinds & 2 == 0
                            && c.card.fixed_mana_value() >= 3
                    })
                    .map(|_| *object),
                (name, _) => packet.targets.iter().filter_map(|t| t.object).find(|r| {
                    let Some(old) = permanent(before, *r) else {
                        return false;
                    };
                    match name {
                        "Fierce Retribution" => {
                            !old.attacking && moved_to(after, *r, Zone::Graveyard)
                        }
                        "Parasitic Grasp" => {
                            !old.has_subtype("Human")
                                && (moved_to(after, *r, Zone::Graveyard)
                                    || permanent(after, *r)
                                        .is_some_and(|new| new.damage > old.damage))
                        }
                        "Alchemist's Retrieval" => {
                            old.controller != packet.controller
                                && returned_to_hand(before, after, old)
                        }
                        _ => false,
                    }
                }),
            };
            if let Some(victim) = victim {
                self.note(coverage, CLEAVE, json!([packet.id, card.name(), victim]));
            }
        }
    }

    fn receipts(&self) -> Option<&[Value]> {
        Some(&self.receipts)
    }
}

fn matchup(pair: usize, colors: u8, events: &[&str]) {
    let set = members(include_str!("../data/sets/vow.json"), 272);
    let workload: Workload =
        serde_json::from_str(include_str!("../data/decks/vow-set-only.json")).unwrap();
    assert_eq!(workload.pairings.len(), 7);
    let mut coverage = WorkloadCoverage::default();
    run_pair::<VowMechanics>("vow", &workload, &set, pair, &mut coverage);
    assert_eq!(coverage.games, 4);
    assert_eq!(coverage.cast_colors & colors, colors);
    assert!(coverage.private_branches > 0);
    for event in events {
        assert!(
            coverage.events.contains_key(event),
            "matchup {pair} missed {event}"
        );
    }
}
#[test]
fn blood_and_training() {
    matchup(0, 4 | 8, &[BLOOD, TRAINING]);
}
#[test]
fn training_and_disturb() {
    matchup(1, 1 | 16, &[TRAINING, DISTURB]);
}
#[test]
fn disturb_and_exploit() {
    matchup(2, 1 | 2, &[DISTURB, EXILE, EXPLOIT]);
}
#[test]
fn exploit_and_werewolves() {
    matchup(3, 2 | 4, &[EXPLOIT, NIGHT]);
}
#[test]
fn werewolves_and_cleave() {
    matchup(4, 8 | 16, &[NIGHT, CLEAVE]);
}
#[test]
fn cleave_and_graveyard() {
    matchup(5, 1 | 4, &[CLEAVE]);
}
#[test]
fn graveyard_and_blood() {
    matchup(6, 2 | 16, &[BLOOD]);
}
#[test]
fn whole_set_is_playable() {
    for (name, id) in members(include_str!("../data/sets/vow.json"), 272) {
        let card = Card::from_name(&name).unwrap();
        assert_eq!(card.info().oracle_id, Some(id.as_str()));
        assert!(card.is_supported(), "gated {name}");
    }
}
