//! Constructed games using the pinned Innistrad: Midnight Hunt membership.
use rustmage::*;
use serde_json::{Value, json};
use std::collections::BTreeSet;

#[path = "support/complete_games.rs"]
mod complete_games;
use complete_games::*;

const COVEN: &str = "A coven effect improved a creature while three different powers were present";
const DISTURB: &str = "A disturbed creature entered transformed from a graveyard cast";
const DISTURB_EXILE: &str = "A disturbed creature went to exile after entering transformed";
const DECAYED: &str = "An attacking decayed Zombie was sacrificed by its end-of-combat trigger";
const FLASHBACK: &str = "A flashback spell resolved from the graveyard and was exiled";
const CLUE: &str = "An investigated Clue was sacrificed and its ability drew a card";
const NIGHT: &str = "A day/night transition transformed a bound permanent in place";
const TRANSITION_PAYOFF: &str = "A day/night observer resolved its printed payoff";
const ADVERSARY: &str =
    "Tainted Adversary’s paid trigger placed counters and created two decayed Zombies per payment";
const VAMPIRE: &str = "A Vampire payoff resolved after an opponent had lost life this turn";

#[derive(Default)]
struct MidMechanics {
    receipts: Vec<Value>,
    investigated: BTreeSet<ObjectRef>,
    clue_abilities: BTreeSet<u64>,
    decayed_attackers: BTreeSet<ObjectRef>,
    disturbed: BTreeSet<ObjectRef>,
    events: BTreeSet<&'static str>,
}

fn permanent(view: &Observation, reference: ObjectRef) -> Option<&ObjectView> {
    view.objects
        .iter()
        .find(|o| o.reference == reference && o.zone == Zone::Battlefield && !o.phased_out)
}

fn entered_or_moved(view: &Observation, old: ObjectRef, zone: Zone) -> Option<&ObjectView> {
    view.objects
        .iter()
        .find(|o| o.id == old.card && o.reference != old && o.zone == zone)
}

fn resolution<'a>(
    before: &'a Observation,
    after: &Observation,
    action: &Action,
) -> Option<&'a SpellView> {
    before.resolving.as_ref().or_else(|| {
        let packet = before.stack.last()?;
        (matches!(action, Action::Pass) && !after.stack.iter().any(|s| s.id == packet.id))
            .then_some(packet)
    })
}

fn flashback_effect(
    before: &Observation,
    after: &Observation,
    packet: &SpellView,
    card: Card,
) -> Option<Value> {
    let player = packet.controller.index();
    match card.name() {
        "Electric Revelation" => {
            let old = before.players[player].cards_drawn_this_turn;
            let new = after.players[player].cards_drawn_this_turn;
            (new.checked_sub(old) == Some(2)).then(|| json!({ "cards_drawn": [old, new] }))
        }
        "Homestead Courage" => packet.targets.iter().find_map(|target| {
            let reference = target.object?;
            let old = permanent(before, reference)?
                .counters
                .get(CounterKind::PlusOne);
            let new = permanent(after, reference)?
                .counters
                .get(CounterKind::PlusOne);
            (new.checked_sub(old) == Some(1))
                .then(|| json!({ "target": reference, "counters": [old, new] }))
        }),
        "Rotten Reunion" | "Secrets of the Key" | "Seize the Storm" => {
            let (subtype, keywords, count) = match card.name() {
                "Rotten Reunion" => ("Zombie", Keywords::DECAYED, 1),
                "Secrets of the Key" => ("Clue", Keywords::NONE, 2),
                _ => ("Elemental", Keywords::TRAMPLE, 1),
            };
            let tokens: Vec<_> = after
                .objects
                .iter()
                .filter(|object| {
                    object.zone == Zone::Battlefield
                        && object.controller == packet.controller
                        && object.is_token()
                        && object.has_subtype(subtype)
                        && object.keywords.contains(keywords)
                        && permanent(before, object.reference).is_none()
                })
                .map(|object| object.reference)
                .collect();
            (tokens.len() == count).then(|| json!({ "subtype": subtype, "tokens": tokens }))
        }
        _ => None,
    }
}

impl MidMechanics {
    fn note(&mut self, coverage: &mut Coverage, name: &'static str, details: Value) {
        self.events.insert(name);
        coverage.note(name);
        self.receipts.push(json!({"event":name,"details":details}));
    }
}

impl Mechanics for MidMechanics {
    fn preferred_action(&self, view: &Observation, actions: &[Action]) -> Option<usize> {
        if view.decision != "priority" || !view.stack.is_empty() {
            return None;
        }
        if let Some(i) = actions
            .iter()
            .position(|a| matches!(a, Action::PlayLand { .. }))
        {
            return Some(i);
        }
        if !self.events.contains(CLUE)
            && let Some(i) = actions.iter().position(|a| {
                let Action::AnnounceActivate { card, .. } = a else {
                    return false;
                };
                self.investigated
                    .iter()
                    .any(|r| r.card == *card && permanent(view, *r).is_some())
            })
        {
            return Some(i);
        }
        actions.iter().position(|a| {
            matches!(
                a,
                Action::AnnounceDisturb { .. } | Action::AnnounceFlashback { .. }
            )
        })
    }

    fn record(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        for packet in &after.stack {
            if before.stack.iter().any(|p| p.id == packet.id) {
                continue;
            }
            if let Some((source, _)) = packet.source_identity() {
                if packet.kind == StackKind::DecayedAttack
                    && permanent(after, source).is_some_and(|o| {
                        o.attacking
                            && o.has_subtype("Zombie")
                            && o.keywords.contains(Keywords::DECAYED)
                    })
                {
                    self.decayed_attackers.insert(source);
                }
                if matches!(packet.kind, StackKind::ActivatedAbility { .. })
                    && self.investigated.contains(&source)
                    && permanent(before, source).is_some()
                    && permanent(after, source).is_none()
                    && after.players[packet.controller.index()].permanents_sacrificed_this_turn
                        > before.players[packet.controller.index()].permanents_sacrificed_this_turn
                {
                    self.clue_abilities.insert(packet.id);
                }
            }
        }
        for source in self.disturbed.clone() {
            if permanent(before, source).is_some()
                && entered_or_moved(after, source, Zone::Exile).is_some()
            {
                self.note(coverage, DISTURB_EXILE, json!([source, before.step]));
                self.disturbed.remove(&source);
            }
        }
        if before.day_night.is_some() && before.day_night != after.day_night {
            for o in before
                .objects
                .iter()
                .filter(|o| o.zone == Zone::Battlefield && !o.phased_out)
            {
                if let Some(new) = permanent(after, o.reference)
                    && let (Some(front), Some(back)) = (&o.face, &new.face)
                    && front.physical_card == back.physical_card
                    && front.back != back.back
                    && back.transforms > front.transforms
                    && o.card
                        .info()
                        .oracle_keywords
                        .iter()
                        .any(|kw| matches!(*kw, "Daybound" | "Nightbound"))
                {
                    self.note(
                        coverage,
                        NIGHT,
                        json!([
                            o.reference,
                            o.name,
                            new.name,
                            before.day_night,
                            after.day_night
                        ]),
                    );
                }
            }
        }
        let Some(packet) = resolution(before, after, action) else {
            return;
        };
        let controller = packet.controller;
        let us = controller.index();
        let them = controller.other().index();
        if self.clue_abilities.contains(&packet.id)
            && after.players[us].cards_drawn_this_turn > before.players[us].cards_drawn_this_turn
        {
            self.note(coverage, CLUE, json!([packet.id, controller]));
        }
        if before.step == Step::EndCombat
            && let Some(batch) = &packet.delayed_sacrifice
            && batch.end_combat
            && after.players[us].permanents_sacrificed_this_turn
                > before.players[us].permanents_sacrificed_this_turn
        {
            for source in &batch.tokens {
                if self.decayed_attackers.contains(source)
                    && permanent(before, *source).is_some()
                    && permanent(after, *source).is_none()
                {
                    self.note(coverage, DECAYED, json!([source, packet.id, batch.id]));
                }
            }
        }
        let Some((source, card)) = packet.source_identity() else {
            return;
        };
        if card.name() == "Secrets of the Key" {
            for o in after.objects.iter().filter(|o| {
                o.zone == Zone::Battlefield
                    && o.is_token()
                    && o.controller == controller
                    && o.has_subtype("Clue")
            }) {
                if permanent(before, o.reference).is_none() {
                    self.investigated.insert(o.reference);
                }
            }
        }
        if matches!(
            card.name(),
            "Candlegrove Witch"
                | "Ritual Guardian"
                | "Duelcraft Trainer"
                | "Dawnhart Wardens"
                | "Ritual of Hope"
        ) {
            let powers = before
                .objects
                .iter()
                .filter(|o| {
                    o.zone == Zone::Battlefield
                        && !o.phased_out
                        && o.controller == controller
                        && o.kinds & 1 != 0
                })
                .map(|o| o.power)
                .collect::<BTreeSet<_>>();
            if powers.len() >= 3
                && (matches!(packet.kind, StackKind::TriggeredAbility { .. })
                    || packet.kind == StackKind::Spell)
                && let Some(witness) = before
                    .objects
                    .iter()
                    .filter(|o| {
                        o.zone == Zone::Battlefield
                            && !o.phased_out
                            && o.controller == controller
                            && o.kinds & 1 != 0
                    })
                    .find(|o| {
                        let Some(new) = permanent(after, o.reference) else {
                            return false;
                        };
                        match card.name() {
                            "Candlegrove Witch" => {
                                o.reference == source
                                    && !o.keywords.contains(Keywords::FLYING)
                                    && new.keywords.contains(Keywords::FLYING)
                            }
                            "Ritual Guardian" => {
                                o.reference == source
                                    && !o.keywords.contains(Keywords::LIFELINK)
                                    && new.keywords.contains(Keywords::LIFELINK)
                            }
                            "Duelcraft Trainer" => {
                                packet.targets.iter().any(|t| t.object == Some(o.reference))
                                    && !o.keywords.contains(Keywords::DOUBLE_STRIKE)
                                    && new.keywords.contains(Keywords::DOUBLE_STRIKE)
                            }
                            "Dawnhart Wardens" => {
                                new.power == o.power + 1 && new.toughness == o.toughness
                            }
                            "Ritual of Hope" => {
                                new.power == o.power + 2 && new.toughness == o.toughness + 1
                            }
                            _ => false,
                        }
                    })
            {
                self.note(
                    coverage,
                    COVEN,
                    json!([packet.id, card.name(), powers, witness.reference]),
                );
            }
        }
        if matches!(packet.kind, StackKind::TriggeredAbility { .. })
            && let Some(count) = packet.x.filter(|&n| n > 0)
            && card.name() == "Tainted Adversary"
            && let Some((old, new)) = permanent(before, source).zip(permanent(after, source))
            && new
                .counters
                .get(CounterKind::PlusOne)
                .checked_sub(old.counters.get(CounterKind::PlusOne))
                == Some(u64::from(count))
        {
            let zombies: Vec<_> = after
                .objects
                .iter()
                .filter(|object| {
                    object.zone == Zone::Battlefield
                        && object.controller == controller
                        && object.is_token()
                        && object.has_subtype("Zombie")
                        && object.keywords.contains(Keywords::DECAYED)
                        && permanent(before, object.reference).is_none()
                })
                .map(|object| object.reference)
                .collect();
            if zombies.len() as u64 == u64::from(count) * 2 {
                self.note(
                    coverage,
                    ADVERSARY,
                    json!([packet.id, card.name(), source, count, zombies]),
                );
            }
        }
        if matches!(packet.kind, StackKind::TriggeredAbility { .. }) {
            let changed = match card.name() {
                "Sunrise Cavalier" => packet.targets.iter().filter_map(|t| t.object).any(|r| {
                    permanent(before, r)
                        .zip(permanent(after, r))
                        .is_some_and(|(old, new)| {
                            new.counters.get(CounterKind::PlusOne)
                                > old.counters.get(CounterKind::PlusOne)
                        })
                }),
                "Brimstone Vandal" => after.players[them].life < before.players[them].life,
                "Obsessive Astronomer" => {
                    after.players[us].cards_drawn_this_turn
                        > before.players[us].cards_drawn_this_turn
                }
                _ => false,
            };
            if changed {
                self.note(
                    coverage,
                    TRANSITION_PAYOFF,
                    json!([packet.id, card.name(), source]),
                );
            }
            if before.players[them].life_lost_this_turn > 0 {
                let reward = match card.name() {
                    "Arrogant Outlaw" => {
                        after.players[us].life >= before.players[us].life + 2
                            && after.players[them].life <= before.players[them].life - 2
                    }
                    "Bat Whisperer" => after.objects.iter().any(|o| {
                        o.zone == Zone::Battlefield
                            && o.controller == controller
                            && o.is_token()
                            && o.has_subtype("Bat")
                            && permanent(before, o.reference).is_none()
                    }),
                    "Stromkirk Bloodthief" | "Vampire Socialite" => {
                        before.objects.iter().any(|o| {
                            o.zone == Zone::Battlefield
                                && o.controller == controller
                                && o.has_subtype("Vampire")
                                && permanent(after, o.reference).is_some_and(|n| {
                                    n.counters.get(CounterKind::PlusOne)
                                        > o.counters.get(CounterKind::PlusOne)
                                })
                        })
                    }
                    _ => false,
                };
                if reward {
                    self.note(
                        coverage,
                        VAMPIRE,
                        json!([
                            packet.id,
                            card.name(),
                            source,
                            before.players[them].life_lost_this_turn
                        ]),
                    );
                }
            }
        }
        if packet.kind != StackKind::Spell || packet.is_copy {
            return;
        }
        let Some(cast) = packet.cast else {
            return;
        };
        if cast.origin != Zone::Graveyard {
            return;
        }
        if cast.method == CastMethod::Flashback
            && entered_or_moved(after, source, Zone::Exile).is_some()
            && let Some(effect) = flashback_effect(before, after, packet, card)
        {
            self.note(
                coverage,
                FLASHBACK,
                json!([packet.id, card.name(), source, effect]),
            );
        }
        if cast.method == CastMethod::Disturb
            && let Some(new) = entered_or_moved(after, source, Zone::Battlefield)
            && new.kinds & 1 != 0
            && new.face.as_ref().is_some_and(|f| f.back)
        {
            self.disturbed.insert(new.reference);
            self.note(
                coverage,
                DISTURB,
                json!([packet.id, source, new.reference, new.name]),
            );
        }
    }

    fn receipts(&self) -> Option<&[Value]> {
        Some(&self.receipts)
    }
}

fn matchup(pair: usize, colors: u8, events: &[&str]) {
    let set = members(include_str!("../data/sets/mid.json"), 272);
    let workload: Workload =
        serde_json::from_str(include_str!("../data/decks/mid-set-only.json")).unwrap();
    assert_eq!(workload.pairings.len(), 7);
    let mut coverage = WorkloadCoverage::default();
    run_pair::<MidMechanics>("mid", &workload, &set, pair, &mut coverage);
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
fn coven_and_spirits() {
    matchup(0, 1 | 16, &[COVEN, DISTURB]);
}
#[test]
fn spirits_and_decayed() {
    matchup(1, 1 | 2, &[DISTURB, DISTURB_EXILE, DECAYED, ADVERSARY]);
}
#[test]
fn decayed_and_flashback() {
    matchup(2, 2 | 4, &[DECAYED, FLASHBACK, CLUE]);
}
#[test]
fn flashback_and_werewolves() {
    matchup(3, 2 | 8, &[FLASHBACK, NIGHT]);
}
#[test]
fn werewolves_and_day() {
    matchup(4, 16 | 8, &[NIGHT, TRANSITION_PAYOFF]);
}
#[test]
fn day_and_vampires() {
    matchup(5, 1 | 8, &[NIGHT, TRANSITION_PAYOFF, VAMPIRE]);
}
#[test]
fn vampires_and_coven() {
    matchup(6, 4 | 8, &[VAMPIRE, COVEN]);
}
#[test]
fn whole_set_is_playable() {
    for (name, id) in members(include_str!("../data/sets/mid.json"), 272) {
        let card = Card::from_name(&name).unwrap();
        assert_eq!(card.info().oracle_id, Some(id.as_str()));
        assert!(card.is_supported(), "gated {name}");
    }
}
