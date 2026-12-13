//! Complete games with the pinned Adventures in the Forgotten Realms card pool.
use rustmage::*;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

#[path = "support/complete_games.rs"]
mod complete_games;
use complete_games::*;

const ROOM: &str = "Dungeon room resolved";
const COMPLETED: &str = "Dungeon completed";
const D20: &str = "D20 result table resolved";
const CLASS: &str = "Class gained a level";
const PACK: &str = "Pack tactics resolved";
const TREASURE: &str = "Treasure paid for a spell";
const EQUIPPED: &str = "Equipment attached";
const LAND: &str = "Creature land attacked";

#[derive(Default)]
struct AfrMechanics {
    seen: BTreeSet<&'static str>,
    receipts: Vec<Value>,
    // Record the original declaration, including signed power, before anything resolves.
    declarations: BTreeMap<ObjectRef, (u32, i128, Vec<ObjectRef>)>,
    animations: BTreeMap<ObjectRef, (u32, u64)>,
    payment_treasures: BTreeMap<u64, ObjectRef>,
    rolls: BTreeMap<u64, Roll>,
}

struct Roll {
    sequence: u64,
    kept: Vec<u16>,
    ignored: Vec<u16>,
    modifier: i64,
    life_before: i128,
    tokens_before: BTreeSet<ObjectRef>,
}

fn permanent(view: &Observation, reference: ObjectRef) -> Option<&ObjectView> {
    view.objects
        .iter()
        .find(|p| p.zone == Zone::Battlefield && p.reference == reference)
}

fn on_board(view: &Observation, id: CardId) -> Option<&ObjectView> {
    view.objects
        .iter()
        .find(|p| p.zone == Zone::Battlefield && p.id == id)
}

fn tokens(view: &Observation, player: Player, subtype: &str) -> BTreeSet<ObjectRef> {
    view.objects
        .iter()
        .filter(|p| {
            p.zone == Zone::Battlefield
                && p.controller == player
                && p.is_token()
                && p.has_subtype(subtype)
        })
        .map(|p| p.reference)
        .collect()
}

fn resolution<'a>(
    before: &'a Observation,
    after: &Observation,
    action: &Action,
) -> Option<&'a SpellView> {
    before.resolving.as_ref().or_else(|| {
        let top = before.stack.last()?;
        (matches!(action, Action::Pass) && after.stack.iter().all(|s| s.id != top.id))
            .then_some(top)
    })
}

fn dungeon_position(view: &Observation, p: Player) -> Option<(ObjectRef, u16)> {
    let position = view.dungeons.as_ref()?[p.index()].current?;
    Some((position.object, position.room))
}

fn creature_land(name: &str) -> bool {
    matches!(name, "Lair of the Hydra" | "Den of the Bugbear")
}

fn activation(action: &Action) -> Option<CardId> {
    match action {
        Action::AnnounceActivate { card, .. } | Action::Activate { card, .. } => Some(*card),
        _ => None,
    }
}

impl AfrMechanics {
    fn note(&mut self, coverage: &mut Coverage, event: &'static str, details: Value) {
        if self.seen.insert(event) {
            coverage.note(event);
            self.receipts
                .push(json!({ "event": event, "details": details }));
        }
    }

    fn record_roll(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        packet: &SpellView,
        card: Card,
    ) {
        let token_type = match card.name() {
            "Swarming Goblins" => Some("Goblin"),
            "Hoarding Ogre" => Some("Treasure"),
            "Sylvan Shepherd" => None,
            _ => return,
        };
        let p = packet.controller;
        if let Some(roll) = &after.last_dice_roll
            && roll.sides == 20
            && roll.player == p
            && !roll.kept.is_empty()
            && before
                .last_dice_roll
                .as_ref()
                .is_none_or(|earlier| earlier.sequence != roll.sequence)
        {
            self.rolls.insert(
                packet.id,
                Roll {
                    sequence: roll.sequence,
                    kept: roll.kept.clone(),
                    ignored: roll.ignored.clone(),
                    modifier: roll.modifier,
                    life_before: before.players[p.index()].life,
                    tokens_before: token_type.map_or_else(BTreeSet::new, |t| tokens(before, p, t)),
                },
            );
        }
        let Some(roll) = self.rolls.get(&packet.id) else {
            return;
        };
        let result = i64::from(*roll.kept.iter().max().unwrap()) + roll.modifier;
        let count = if result < 10 {
            1
        } else if result < 20 {
            2
        } else if token_type.is_none() {
            5
        } else {
            3
        };
        let outcome = if let Some(subtype) = token_type {
            let created: Vec<_> = tokens(after, p, subtype)
                .difference(&roll.tokens_before)
                .copied()
                .collect();
            (created.len() == count).then(|| json!({ "created": created, "subtype": subtype }))
        } else {
            let final_life = after.players[p.index()].life;
            (final_life - roll.life_before == count as i128)
                .then(|| json!({ "life_before": roll.life_before, "life_after": final_life }))
        };
        if let Some(outcome) = outcome {
            let receipt = json!({ "source": card.name(), "packet": packet.id, "roll": roll.sequence, "kept": roll.kept, "ignored": roll.ignored, "modifier": roll.modifier, "result": result, "outcome": outcome });
            self.note(coverage, D20, receipt);
            self.rolls.remove(&packet.id);
        }
    }

    fn record_room(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        packet: &SpellView,
        source: ObjectRef,
        card: Card,
        index: u16,
    ) {
        if card.name() != "Lost Mine of Phandelver" {
            return;
        }
        let Some(room) = card.dungeon_rooms().get(usize::from(index)) else {
            return;
        };
        let p = packet.controller;
        let us = p.index();
        let them = p.other().index();
        let effect = match room.name {
            "Goblin Lair" | "Mine Tunnels" => {
                let subtype = if room.name == "Goblin Lair" {
                    "Goblin"
                } else {
                    "Treasure"
                };
                let previous = tokens(before, p, subtype);
                let created: Vec<_> = tokens(after, p, subtype)
                    .difference(&previous)
                    .copied()
                    .collect();
                (created.len() == 1).then(|| json!({"token":created[0], "subtype":subtype}))
            }
            "Dark Pool"
                if after.players[us].life == before.players[us].life + 1
                    && after.players[them].life == before.players[them].life - 1 =>
            {
                Some(
                    json!({"prior_life":[before.players[us].life,before.players[them].life], "later_life":[after.players[us].life,after.players[them].life]}),
                )
            }
            "Temple of Dumathoin"
                if after.players[us].cards_drawn_this_turn
                    == before.players[us].cards_drawn_this_turn + 1 =>
            {
                Some(json!({"cards_drawn":1}))
            }
            _ => None,
        };
        if let Some(effect) = effect {
            self.note(coverage,ROOM,json!({"command_source":source, "packet":packet.id, "room":room.name, "index":index, "effect":effect}));
        }
    }

    fn record_pack(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        packet: &SpellView,
        source: ObjectRef,
        card: Card,
    ) {
        let Some((turn, total, declared)) = self.declarations.get(&source) else {
            return;
        };
        if *turn != before.turn || *total < 6 {
            return;
        }
        let p = packet.controller;
        let changed = match card.name() {
            "Gnoll Hunter" => permanent(before, source)
                .zip(permanent(after, source))
                .is_some_and(|(a, b)| {
                    b.counters.get(CounterKind::PlusOne) == a.counters.get(CounterKind::PlusOne) + 1
                }),
            "Hobgoblin Captain" => permanent(before, source)
                .zip(permanent(after, source))
                .is_some_and(|(a, b)| {
                    !a.keywords.contains(Keywords::FIRST_STRIKE)
                        && b.keywords.contains(Keywords::FIRST_STRIKE)
                }),
            "Werewolf Pack Leader" => {
                after.players[p.index()].cards_drawn_this_turn
                    == before.players[p.index()].cards_drawn_this_turn + 1
            }
            "Intrepid Outlander" => {
                dungeon_position(before, p) != dungeon_position(after, p)
                    && dungeon_position(after, p).is_some()
            }
            "Battle Cry Goblin" => {
                let prior = tokens(before, p, "Goblin");
                tokens(after, p, "Goblin")
                    .difference(&prior)
                    .any(|r| permanent(after, *r).is_some_and(|g| g.attacking && g.tapped))
            }
            "Targ Nar, Demon-Fang Gnoll" => declared.iter().any(|r| {
                permanent(before, *r)
                    .zip(permanent(after, *r))
                    .is_some_and(|(a, b)| a.attacking && b.power == a.power + 1)
            }),
            _ => false,
        };
        if changed {
            let facts = json!({"source":source,"name":card.name(),"packet":packet.id,"declared":declared,"signed_power":total,"turn":turn});
            self.note(coverage, PACK, facts);
        }
    }

    fn record_completion(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
    ) {
        let (Some(old), Some(new)) = (&before.dungeons, &after.dungeons) else {
            return;
        };
        for p in [Player::P0, Player::P1] {
            let (prior, next) = (&old[p.index()], &new[p.index()]);
            let Some(room) = prior.current else { continue };
            if !room.dungeon.dungeon_rooms()[usize::from(room.room)]
                .exits
                .is_empty()
            {
                continue;
            }
            let count = |v: &[(Card, u64)]| {
                v.iter()
                    .find(|(d, _)| *d == room.dungeon)
                    .map_or(0, |(_, n)| *n)
            };
            let (was, now) = (count(&prior.completed), count(&next.completed));
            if now == was + 1 && next.current.is_none_or(|curr| curr.object != room.object) {
                self.note(coverage,COMPLETED,json!({"owner":p,"name":room.dungeon.name(),"command_source":room.object,"last_room":room.room_name,"before":was,"after":now}));
            }
        }
    }
}

impl Mechanics for AfrMechanics {
    fn preferred_action(&self, view: &Observation, actions: &[Action]) -> Option<usize> {
        // Choose actual graph edges through the legal action surface, in ordinary turn order.
        if let Some(i) = actions.iter().position(|a| matches!(a,Action::ChooseDungeon{dungeon} if dungeon.name()=="Lost Mine of Phandelver")) {return Some(i)}
        if let Some(current) = view
            .dungeons
            .as_ref()
            .and_then(|d| d[view.viewer.index()].current)
            && current.dungeon.name() == "Lost Mine of Phandelver"
        {
            let next = match current.room_name {
                "Cave Entrance" => Some(1),
                "Goblin Lair" => Some(4),
                _ => None,
            };
            if let Some(i) = actions
                .iter()
                .position(|a| matches!(a,Action::ChooseDungeonRoom{room} if Some(*room)==next))
            {
                return Some(i);
            }
        }
        if let Some(cast) = &view.announcing {
            if cast.kind == StackKind::Spell && !self.seen.contains(TREASURE) {
                if !self.payment_treasures.contains_key(&cast.id)
                    && let Some((i, _)) = actions
                        .iter()
                        .enumerate()
                        .filter_map(|(i, a)| {
                            let Action::ActivateMana {
                                card, production, ..
                            } = a
                            else {
                                return None;
                            };
                            let token = on_board(view, *card)?;
                            if !token.is_token() || !token.has_subtype("Treasure") {
                                return None;
                            }
                            let compatible = view.announcing_cost.as_ref().is_some_and(|cost| {
                                cost.colored
                                    .iter()
                                    .zip(production)
                                    .any(|(required, mana)| *required > 0 && *mana > 0)
                            });
                            Some((i, compatible))
                        })
                        .max_by_key(|(_, covered)| *covered)
                {
                    return Some(i);
                }
                if let Some((i, _)) = actions
                    .iter()
                    .enumerate()
                    .filter_map(|(i, a)| match a {
                        Action::ChooseManaLotSpend { amount } => Some((i, *amount)),
                        _ => None,
                    })
                    .max_by_key(|(_, n)| *n)
                {
                    return Some(i);
                }
            }
            if let Some((source, card)) = cast.source_identity()
                && creature_land(card.name())
            {
                if let Some(i) = actions.iter().position(|a| {
                    matches!(a, Action::ChooseX { value: 1 } | Action::PayCosts { .. })
                }) {
                    return Some(i);
                }
                if let Some(i) = actions
                    .iter()
                    .position(|a| matches!(a,Action::TapMana{card} if *card!=source.card))
                {
                    return Some(i);
                }
            }
        }
        if view.active != view.viewer
            || view.step != Step::Main1
            || !view.stack.is_empty()
            || view.resolving.is_some()
        {
            return None;
        }
        if let Some(i) = actions
            .iter()
            .position(|a| matches!(a, Action::PlayLand { .. }))
        {
            return Some(i);
        }
        for goal in [EQUIPPED, CLASS, LAND] {
            if self.seen.contains(goal) {
                continue;
            }
            if let Some(i) = actions.iter().position(|a| {
                let Some(source) = activation(a).and_then(|id| on_board(view, id)) else {
                    return false;
                };
                if source.controller != view.viewer {
                    return false;
                }
                match goal {
                    EQUIPPED => source.has_subtype("Equipment") && source.attached_to.is_none(),
                    CLASS => source.class_level.is_some_and(|level| level < 3),
                    LAND => {
                        creature_land(source.name)
                            && !source.is_creature()
                            && !source.tapped
                            && !source.entered_this_turn
                            && view
                                .objects
                                .iter()
                                .filter(|land| {
                                    land.zone == Zone::Battlefield
                                        && land.controller == view.viewer
                                        && land.id != source.id
                                        && land.kinds & 2 != 0
                                        && !land.tapped
                                })
                                .count()
                                >= if source.name == "Lair of the Hydra" {
                                    2
                                } else {
                                    4
                                }
                    }
                    _ => false,
                }
            }) {
                return Some(i);
            }
        }
        if !self.seen.contains(TREASURE) && !tokens(view, view.viewer, "Treasure").is_empty() {
            return actions
                .iter()
                .position(|a| matches!(a, Action::AnnounceCast { .. }));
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
        self.record_completion(coverage, before, after);
        if let Action::ActivateMana { card, .. } = action
            && let Some(proposal) = before
                .announcing
                .as_ref()
                .filter(|s| s.kind == StackKind::Spell)
            && let Some(treasure) = on_board(before, *card)
            && treasure.controller == proposal.controller
            && treasure.is_token()
            && treasure.has_subtype("Treasure")
            && permanent(after, treasure.reference).is_none()
        {
            self.payment_treasures
                .insert(proposal.id, treasure.reference);
        }
        if matches!(action, Action::FinishAttackers) {
            let declared: Vec<_> = before
                .attackers
                .iter()
                .filter_map(|id| on_board(before, *id))
                .collect();
            let power = declared.iter().map(|p| p.power).sum::<i128>();
            let objects: Vec<_> = declared.iter().map(|p| p.reference).collect();
            for p in declared {
                self.declarations
                    .insert(p.reference, (before.turn, power, objects.clone()));
                if let Some(&(turn, packet)) = self.animations.get(&p.reference)
                    && turn == before.turn
                    && p.is_creature()
                    && p.kinds & 2 != 0
                    && permanent(after, p.reference).is_some_and(|p| p.attacking)
                {
                    self.note(coverage,LAND,json!({"land":p.name,"object":p.reference,"activation":packet,"turn":turn,"attackers":objects}));
                }
            }
        }
        for spell in &after.stack {
            if spell.kind != StackKind::Spell
                || spell.is_copy
                || before.stack.iter().any(|s| s.id == spell.id)
            {
                continue;
            }
            if let Some(cast) = spell.cast
                && cast.treasure_mana_units > 0
                && let Some((source, card)) = spell.source_identity()
            {
                let sacrificed_during_payment = self.payment_treasures.get(&spell.id).copied();
                self.note(coverage, TREASURE, json!({
                    "spell": card.name(), "source": source, "packet": spell.id, "caster": cast.caster,
                    "treasure_mana_units": cast.treasure_mana_units,
                    "treasure_sacrificed_during_payment": sacrificed_during_payment,
                }));
            }
        }
        let Some(packet) = resolution(before, after, action) else {
            return;
        };
        let Some((source, card)) = packet.source_identity() else {
            return;
        };
        match packet.kind {
            StackKind::TriggeredAbility { ability } => {
                self.record_roll(coverage, before, after, packet, card);
                self.record_room(coverage, before, after, packet, source, card, ability);
                self.record_pack(coverage, before, after, packet, source, card);
            }
            StackKind::ActivatedAbility { .. } => {
                let Some((old, new)) = permanent(before, source).zip(permanent(after, source))
                else {
                    return;
                };
                if let (Some(prior), Some(next)) = (old.class_level, new.class_level)
                    && next == prior + 1
                {
                    self.note(coverage,CLASS,json!({"class":card.name(),"source":source,"packet":packet.id,"old":prior,"new":next}));
                }
                if new.has_subtype("Equipment")
                    && let Some(recipient) = new.attached_to
                    && old.attached_to != Some(recipient)
                    && packet.targets.iter().any(|t| t.object == Some(recipient))
                    && permanent(after, recipient)
                        .is_some_and(|r| r.is_creature() && r.controller == packet.controller)
                {
                    self.note(coverage,EQUIPPED,json!({"equipment":card.name(),"source":source,"recipient":recipient,"packet":packet.id}));
                }
                if creature_land(card.name())
                    && !old.is_creature()
                    && new.is_creature()
                    && new.kinds & 2 != 0
                {
                    self.animations.insert(source, (after.turn, packet.id));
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
fn adventures_in_the_forgotten_realms_complete_games() {
    let set = members(include_str!("../data/sets/afr.json"), 266);
    let workload: Workload =
        serde_json::from_str(include_str!("../data/decks/afr-set-only.json")).unwrap();
    let deck_ids: BTreeSet<_> = workload
        .pairings
        .iter()
        .flat_map(|p| [&p.p0, &p.p1])
        .collect();
    assert_eq!((deck_ids.len(), workload.pairings.len()), (6, 6));
    let mut coverage = WorkloadCoverage::default();
    for pair in 0..workload.pairings.len() {
        run_pair::<AfrMechanics>("afr", &workload, &set, pair, &mut coverage)
    }
    assert_eq!(coverage.games, 24);
    assert_eq!(coverage.cast_colors, 31);
    assert!(coverage.private_branches > 0);
    for event in [ROOM, COMPLETED, D20, CLASS, PACK, TREASURE, EQUIPPED, LAND] {
        assert!(
            coverage.events.contains_key(event),
            "AFR games did not exercise {event}"
        );
    }
}

#[test]
fn every_forgotten_realms_identity_is_playable() {
    for (name, oracle_id) in members(include_str!("../data/sets/afr.json"), 266) {
        let card = Card::from_name(&name).unwrap();
        assert_eq!(card.info().oracle_id, Some(oracle_id.as_str()));
        assert!(card.is_supported(), "gated {name}");
    }
}
