//! Ixalan gameplay receipts from complete games played with the set's own cards.
use rustmage::*;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

#[path = "support/complete_games.rs"]
mod complete_games;
use complete_games::*;

const SET: &str = include_str!("../data/sets/xln.json");
const DECKS: &str = include_str!("../data/decks/xln-set-only.json");
const MEMBER_COUNT: usize = 274;

const EXPLORE_LAND: &str = "Explore put a revealed land into hand";
const EXPLORE_NONLAND: &str = "Explore resolved a nonland choice and put a counter on the explorer";
const RAID: &str = "A declared attacker enabled a Raid effect";
const ENRAGE: &str = "Actual damage triggered Enrage and its effect resolved";
const TREASURE: &str = "A produced Treasure was sacrificed to pay for a spell";
const TRANSFORM: &str = "A resolving ability turned an exact permanent into its land face";
const GALLEON_TRANSFORM: &str = "Galleon was exiled after combat and returned as a fresh land";
const CREW: &str = "A paid and resolved Crew ability let its Vehicle attack";
const TERRITORY: &str = "Unclaimed Territory mana paid for a creature of the chosen type";

#[derive(Default)]
struct IxalanMechanics {
    events: BTreeSet<&'static str>,
    receipts: Vec<Value>,
    attacks: BTreeMap<Player, (u32, Vec<ObjectRef>)>,
    treasures: BTreeMap<ObjectRef, (u64, ObjectRef)>,
    mana_for_cast: Vec<ProducedMana>,
}

fn object(view: &Observation, id: CardId) -> Option<&ObjectView> {
    view.objects.iter().find(|row| row.id == id)
}

fn exact(view: &Observation, reference: ObjectRef) -> Option<&ObjectView> {
    object(view, reference.card).filter(|row| row.reference == reference)
}

fn source_named(packet: &SpellView, names: &[&str]) -> bool {
    packet
        .source_identity()
        .is_some_and(|(_, card)| names.contains(&card.name()))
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

fn entered(after: &Observation, source: ObjectRef, player: Player) -> Option<&ObjectView> {
    object(after, source.card).filter(|row| {
        row.zone == Zone::Battlefield
            && row.controller == player
            && row.reference.generation > source.generation
    })
}

#[derive(Clone, Copy)]
enum ManaKind {
    Treasure,
    ChosenType(CreatureType),
}

#[derive(Clone, Copy)]
struct ProducedMana {
    kind: ManaKind,
    source: ObjectRef,
    player: Player,
    spell: u64,
    color: usize,
}

impl ProducedMana {
    fn balance(self, lots: &[ManaLotView]) -> Mana {
        let mut available = [0; 6];
        for lot in lots.iter().filter(|lot| lot.player == self.player) {
            let matches = match self.kind {
                ManaKind::Treasure => lot.treasure_source,
                ManaKind::ChosenType(chosen) => {
                    lot.restriction == ManaRestrictionView::CreatureSpell(chosen)
                }
            };
            if matches {
                for (sum, amount) in available.iter_mut().zip(lot.amounts) {
                    *sum += amount;
                }
            }
        }
        available
    }

    fn uniquely_available(self, lots: &[ManaLotView]) -> bool {
        let balance = self.balance(lots);
        balance[self.color] == 1 && balance.into_iter().sum::<u32>() == 1
    }
}

#[test]
fn receipt_ignores_a_mana_pool_where_multiple_treasures_could_fund_the_cast() {
    let produced = ProducedMana {
        kind: ManaKind::Treasure,
        source: ObjectRef {
            card: 1,
            generation: 1,
        },
        player: Player::P0,
        spell: 2,
        color: 1,
    };
    let mut lot = ManaLotView {
        player: Player::P0,
        lot: 0,
        producer: None,
        restriction: ManaRestrictionView::Unrestricted,
        spell_bonus: ManaSpellBonusView::None,
        retention: ManaRetention::Step,
        copy_source: None,
        cave_source: false,
        treasure_source: true,
        creature_source: false,
        snow_source: false,
        amounts: [0, 1, 0, 0, 0, 0],
    };
    assert!(produced.uniquely_available(std::slice::from_ref(&lot)));
    lot.amounts[1] = 2;
    assert!(!produced.uniquely_available(&[lot]));
}

impl IxalanMechanics {
    fn note(&mut self, coverage: &mut Coverage, event: &'static str, details: Value) {
        if self.events.insert(event) {
            coverage.note(event);
            self.receipts
                .push(json!({"event": event, "details": details}));
        }
    }

    fn record_explore(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
    ) {
        let Some(result) = &after.last_explore else {
            return;
        };
        if before
            .last_explore
            .as_ref()
            .is_some_and(|old| old.sequence >= result.sequence)
        {
            return;
        }
        let Some(revealed) = &result.revealed else {
            return;
        };
        let Some(packet) = before.resolving.as_ref().or_else(|| before.stack.last()) else {
            return;
        };
        let Some((source, _)) = packet.source_identity() else {
            return;
        };
        if source != result.explorer.object
            || !source_named(
                packet,
                &[
                    "Merfolk Branchwalker",
                    "Tishana's Wayfinder",
                    "Ixalli's Diviner",
                    "Seekers' Squire",
                    "Dire Fleet Interloper",
                ],
            )
        {
            return;
        }
        let player = result.explorer.controller.index();
        let evidence = json!({"packet": packet.id, "explorer": source, "revealed": revealed,
            "destination": result.destination, "result": result.result});
        if result.destination == Some(Zone::Hand)
            && !result.counter_added
            && result.result.is_some_and(|hand| {
                exact(after, hand).is_some_and(|row| row.zone == Zone::Hand && row.card.is_land())
            })
            && after.players[player].hand_count > before.players[player].hand_count
        {
            self.note(coverage, EXPLORE_LAND, evidence);
        } else if matches!(result.destination, Some(Zone::Library | Zone::Graveyard))
            && result.counter_added
            && exact(after, source).is_some_and(|row| row.counters.plus_one > 0)
        {
            self.note(coverage, EXPLORE_NONLAND, evidence);
        }
    }

    fn record_combat(&mut self, coverage: &mut Coverage, before: &Observation, action: &Action) {
        if !matches!(action, Action::FinishAttackers) {
            return;
        }
        let attackers: Vec<_> = before
            .attack_declarations
            .iter()
            .filter_map(|attack| object(before, attack.card).map(|row| row.reference))
            .collect();
        self.attacks
            .insert(before.viewer, (before.turn, attackers.clone()));
        for crew in &before.crewed_vehicles {
            if crew.resolved && !crew.contributors.is_empty() && attackers.contains(&crew.vehicle) {
                self.note(
                    coverage,
                    CREW,
                    json!({"vehicle": crew.vehicle,
                    "contributors": crew.contributors, "declared": attackers, "turn": before.turn}),
                );
            }
        }
    }

    fn record_payment(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        if let Action::ActivateMana {
            card, production, ..
        } = action
            && let Some(spell) = before
                .announcing
                .as_ref()
                .filter(|item| item.kind == StackKind::Spell)
            && let Some(source) = object(before, *card)
            && let Some(color) = production[..5].iter().position(|&amount| amount == 1)
        {
            let kind = if self.treasures.contains_key(&source.reference)
                && exact(after, source.reference).is_none()
            {
                Some(ManaKind::Treasure)
            } else if source.name == "Unclaimed Territory"
                && exact(after, source.reference).is_some_and(|row| row.tapped)
                && let Some(EntryChoiceValue::CreatureType(chosen)) = source.entry_choice
            {
                Some(ManaKind::ChosenType(chosen))
            } else {
                None
            };
            if let Some(kind) = kind {
                let produced = ProducedMana {
                    kind,
                    source: source.reference,
                    player: before.viewer,
                    spell: spell.id,
                    color,
                };
                // Equivalent mana lots may hide their producers. The paid
                // spell can identify this source only while its unit is unique.
                if produced.balance(&before.mana_lots) == [0; 6]
                    && produced.uniquely_available(&after.mana_lots)
                {
                    self.mana_for_cast.push(produced);
                }
            }
        }

        let received = std::mem::take(&mut self.mana_for_cast);
        for mana in received {
            if let Some(spell) = after.stack.iter().find(|spell| {
                spell.id == mana.spell
                    && spell.kind == StackKind::Spell
                    && spell.controller == mana.player
            }) && mana.uniquely_available(&before.mana_lots)
                && mana.balance(&after.mana_lots) == [0; 6]
            {
                match mana.kind {
                    ManaKind::Treasure
                        if spell.cast.is_some_and(|paid| paid.treasure_mana_units > 0) =>
                    {
                        let (packet, producer) = self.treasures[&mana.source];
                        self.note(
                            coverage,
                            TREASURE,
                            json!({"created_by": packet, "producer": producer,
                            "token": mana.source, "spell": spell.id, "color": mana.color }),
                        );
                    }
                    ManaKind::ChosenType(chosen)
                        if spell.source_identity().is_some_and(|(_, card)| {
                            card.is_creature() && card.has_subtype(chosen.name())
                        }) =>
                    {
                        self.note(
                            coverage,
                            TERRITORY,
                            json!({"land": mana.source, "creature_type": chosen,
                            "spell": spell.id, "color": mana.color}),
                        );
                    }
                    _ => {}
                }
            } else if after
                .announcing
                .as_ref()
                .is_some_and(|item| item.id == mana.spell)
                && before.turn == after.turn
                && before.step == after.step
                && mana.uniquely_available(&after.mana_lots)
            {
                self.mana_for_cast.push(mana);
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
        let own = player.index();
        let other = player.other().index();
        let same_turn_attacks = self
            .attacks
            .get(&player)
            .filter(|(turn, attackers)| *turn == before.turn && !attackers.is_empty());
        let triggered = matches!(packet.kind, StackKind::TriggeredAbility { .. });
        let new_permanents = after.objects.iter().filter(|row| {
            row.zone == Zone::Battlefield
                && row.controller == player
                && exact(before, row.reference)
                    .is_none_or(|previous| previous.zone != Zone::Battlefield)
        });
        let new_treasures: Vec<_> = new_permanents
            .clone()
            .filter(|row| row.is_token() && row.has_subtype("Treasure"))
            .map(|row| row.reference)
            .collect();
        let raid_effect = match card.name() {
            "Rigging Runner" | "Storm Fleet Aerialist" if packet.kind == StackKind::Spell => {
                entered(after, source, player)
                    .filter(|row| row.counters.plus_one > 0)
                    .map(|row| row.reference)
            }
            "Storm Fleet Spy"
                if triggered && after.players[own].hand_count > before.players[own].hand_count =>
            {
                Some(source)
            }
            "Deadeye Tormentor"
                if triggered
                    && after.players[other].hand_count < before.players[other].hand_count =>
            {
                Some(source)
            }
            "Heartless Pillage" if packet.kind == StackKind::Spell => {
                new_treasures.first().copied()
            }
            _ => None,
        };
        if let Some((turn, attackers)) = same_turn_attacks
            && let Some(effect) = raid_effect
        {
            let receipt = json!({"packet": packet.id, "effect": effect, "source": source,
                "attackers": attackers, "turn": turn});
            self.note(coverage, RAID, receipt);
        }

        if triggered
            && let Some(damage) = packet.damage_received.as_ref()
            && damage.recipient == source
            && damage.amount > 0
        {
            let effect = match card.name() {
                "Ripjaw Raptor"
                    if after.players[own].hand_count > before.players[own].hand_count =>
                {
                    Some(source)
                }
                "Ravenous Daggertooth"
                    if after.players[own].life - before.players[own].life == 2 =>
                {
                    Some(source)
                }
                "Raptor Hatchling" => new_permanents
                    .clone()
                    .find(|row| {
                        row.is_token()
                            && row.has_subtype("Dinosaur")
                            && row.keywords.contains(Keywords::TRAMPLE)
                    })
                    .map(|row| row.reference),
                "Ranging Raptors" => new_permanents
                    .clone()
                    .find(|row| row.card.is_land() && row.tapped)
                    .map(|row| row.reference),
                _ => None,
            };
            if let Some(effect) = effect {
                self.note(
                    coverage,
                    ENRAGE,
                    json!({"source": source, "damage_trigger": packet.id,
                    "damage": damage.amount, "effect_object": effect, "effect": card.name()}),
                );
            }
        }

        for token in new_treasures {
            self.treasures.insert(token, (packet.id, source));
        }

        if card.name() == "Conqueror's Galleon"
            && triggered
            && before.step == Step::EndCombat
            && exact(before, source).is_some_and(|row| {
                row.zone == Zone::Battlefield && row.name == "Conqueror's Galleon"
            })
            && let Some(back) = entered(after, source, player)
            && back.name == "Conqueror's Foothold"
            && back.card.is_land()
            && !back.tapped
            && back.reference.generation == source.generation + 2
        {
            self.note(
                coverage,
                GALLEON_TRANSFORM,
                json!({"packet": packet.id, "exiled": source,
                "land": back.reference, "controller": player}),
            );
        }

        if matches!(
            card.name(),
            "Legion's Landing" | "Treasure Map" | "Growing Rites of Itlimoc"
        ) && let Some(front) = exact(before, source)
            && let Some(back) = exact(after, source)
            && let (Some(previous_face), Some(current_face)) = (&front.face, &back.face)
            && !previous_face.back
            && current_face.back
            && back.card.is_land()
            && previous_face.transforms.checked_add(1) == Some(current_face.transforms)
        {
            self.note(
                coverage,
                TRANSFORM,
                json!({"packet": packet.id, "permanent": source,
                "front": front.name, "back": back.name, "transforms": current_face.transforms}),
            );
        }
    }
}

impl Mechanics for IxalanMechanics {
    fn preferred_action(&self, before: &Observation, actions: &[Action]) -> Option<usize> {
        let missing = |event| !self.events.contains(event);
        let player = before.viewer;
        let own = || {
            before
                .objects
                .iter()
                .filter(|row| row.zone == Zone::Battlefield && row.controller == player)
        };
        let preserve_attacker = |row: &ObjectView| {
            row.is_creature()
                && !row.tapped
                && !row.summoning_sick
                && (missing(GALLEON_TRANSFORM) && row.name == "Conqueror's Galleon"
                    || missing(CREW) && row.has_subtype("Vehicle"))
        };
        if before.decision == "priority"
            && before.active == player
            && matches!(before.step, Step::Main1 | Step::BeginCombat)
            && own().any(preserve_attacker)
        {
            return actions.iter().position(|action| *action == Action::Pass);
        }
        let announced = before.announcing.as_ref();
        let choice = actions.iter().position(|action| match action {
            Action::AnnounceCast { card } | Action::Cast { card, .. } => object(before, *card)
                .is_some_and(|row| match row.name {
                    "Storm Fleet Spy"
                    | "Storm Fleet Aerialist"
                    | "Rigging Runner"
                    | "Heartless Pillage" => {
                        missing(RAID) && before.players[player.index()].attacked_this_turn
                    }
                    "Merfolk Branchwalker"
                    | "Ixalli's Diviner"
                    | "Seekers' Squire"
                    | "Tishana's Wayfinder" => missing(EXPLORE_LAND) || missing(EXPLORE_NONLAND),
                    "Raptor Hatchling" | "Ranging Raptors" | "Ripjaw Raptor" => missing(ENRAGE),
                    "Sailor of Means" | "Captain Lannery Storm" => missing(TREASURE),
                    "Sleek Schooner" | "Fell Flagship" => missing(CREW),
                    "Conqueror's Galleon" => missing(GALLEON_TRANSFORM),
                    "Legion's Landing" | "Treasure Map" | "Growing Rites of Itlimoc" => {
                        missing(TRANSFORM)
                    }
                    _ => false,
                }),
            Action::ChooseTarget {
                target: Target::Card(id),
            } if missing(ENRAGE) => {
                announced.is_some_and(|item| source_named(item, &["Rile", "Savage Stomp"]))
                    && object(before, *id).is_some_and(|row| {
                        row.controller == player
                            && matches!(
                                row.name,
                                "Raptor Hatchling" | "Ranging Raptors" | "Ripjaw Raptor"
                            )
                    })
            }
            Action::AnnounceActivate {
                card, ability: 0, ..
            } if before.active == player && before.stack.is_empty() => object(before, *card)
                .is_some_and(|row| match row.name {
                    "Sleek Schooner" | "Fell Flagship" => {
                        missing(CREW)
                            && before.step == Step::BeginCombat
                            && !row.summoning_sick
                            && row.kinds & 1 == 0
                    }
                    "Conqueror's Galleon" => {
                        missing(GALLEON_TRANSFORM)
                            && before.step == Step::BeginCombat
                            && !row.summoning_sick
                            && row.kinds & 1 == 0
                    }
                    "Treasure Map" => missing(TRANSFORM),
                    _ => false,
                }),
            Action::Attack { card } if missing(CREW) || missing(GALLEON_TRANSFORM) => {
                object(before, *card).is_some_and(|row| {
                    before
                        .crewed_vehicles
                        .iter()
                        .any(|history| history.vehicle == row.reference && history.resolved)
                })
            }
            Action::Attack { .. }
                if missing(TRANSFORM) && own().any(|row| row.name == "Legion's Landing") =>
            {
                true
            }
            Action::ChooseEntryValue {
                value: EntryChoiceValue::CreatureType(chosen),
            } if missing(TERRITORY) => before.objects.iter().any(|row| {
                row.zone == Zone::Hand
                    && row.owner == player
                    && row.card.is_creature()
                    && row.has_subtype(chosen.name())
            }),
            Action::ActivateMana {
                card, production, ..
            } if announced.is_some() => object(before, *card).is_some_and(|row| {
                let pays_color = before.payment_request.as_ref().is_none_or(|request| {
                    production
                        .iter()
                        .zip(request.required)
                        .zip(before.players[player.index()].mana)
                        .any(|((&made, need), has)| made > 0 && need > has)
                });
                pays_color
                    && (missing(TREASURE) && self.treasures.contains_key(&row.reference)
                        || missing(TERRITORY)
                            && row.name == "Unclaimed Territory"
                            && production[..5].contains(&1))
            }),
            _ => false,
        });
        if choice.is_some() || before.decision != "priority" {
            return choice;
        }
        if missing(RAID)
            && before.active == player
            && before.step == Step::Main1
            && own().any(|row| {
                row.kinds & 1 != 0
                    && !row.tapped
                    && !row.keywords.contains(Keywords::DEFENDER)
                    && (!row.summoning_sick || row.keywords.contains(Keywords::HASTE))
            })
        {
            let default = actions.get(policy::smoke_index_from_observation(before, actions))?;
            if let Action::AnnounceCast { card } | Action::Cast { card, .. } = default
                && object(before, *card).is_some_and(|row| {
                    matches!(
                        row.name,
                        "Heartless Pillage"
                            | "Storm Fleet Spy"
                            | "Storm Fleet Aerialist"
                            | "Rigging Runner"
                    )
                })
            {
                return actions.iter().position(|action| *action == Action::Pass);
            }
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
        self.record_explore(coverage, before, after);
        self.record_combat(coverage, before, action);
        if let Some(packet) = finished(before, after, action) {
            self.record_resolution(coverage, before, after, packet);
        }
        self.record_payment(coverage, before, after, action);
    }

    fn receipts(&self) -> Option<&[Value]> {
        Some(&self.receipts)
    }
}

#[test]
fn ixalan_complete_games_exercise_exact_rules_interactions() {
    let members = members(SET, MEMBER_COUNT);
    let workload: Workload = serde_json::from_str(DECKS).unwrap();
    assert_eq!(workload.pairings.len(), 8);
    let mut coverage = WorkloadCoverage::default();
    for pair in 0..workload.pairings.len() {
        run_pair::<IxalanMechanics>("xln", &workload, &members, pair, &mut coverage);
    }
    assert_eq!(coverage.games, 32);
    assert_eq!(coverage.cast_colors, 31);
    assert!(coverage.private_branches > 0);
    for event in [
        EXPLORE_LAND,
        EXPLORE_NONLAND,
        RAID,
        ENRAGE,
        TREASURE,
        TRANSFORM,
        GALLEON_TRANSFORM,
        CREW,
        TERRITORY,
    ] {
        assert!(
            coverage.events.contains_key(event),
            "XLN games did not exercise {event}. Witnessed {:?}",
            coverage.events,
        );
    }
}

#[test]
fn every_ixalan_identity_is_playable() {
    for (name, oracle) in members(SET, MEMBER_COUNT) {
        let card = Card::from_name(&name).unwrap_or_else(|| panic!("missing {name}"));
        assert_eq!(card.info().oracle_id, Some(oracle.as_str()));
        assert!(card.is_supported(), "gated {name}");
    }
}
