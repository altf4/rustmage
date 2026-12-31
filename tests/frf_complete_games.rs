//! Fate Reforged constructed games. Each mechanic needs an observable result.
use rustmage::*;
use rustmage_core::cards::{CREATURE_KIND, colors};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

#[path = "support/complete_games.rs"]
mod complete_games;
use complete_games::*;

const SET: &str = include_str!("../data/sets/frf.json");
const DECKS: &str = include_str!("../data/decks/frf-set.json");
const MEMBERS: usize = 180;

const MANIFEST: &str = "Both seats saw a manifested 2/2 whose face was private to its controller";
const TURN_UP: &str = "Paying the manifest cost turned up the same creature";
const BOLSTER: &str = "Bolster put counters on a creature with the least toughness";
const DASH: &str = "A dashed creature attacked immediately and returned at the end step";
const DELVE: &str = "Actual graveyard exiles paid for generic mana on a cast spell";
const FEROCIOUS: &str = "A creature with power four or greater enabled a ferocious payoff";
const PROWESS: &str = "A noncreature cast triggered a +1/+1 boost before the spell resolved";
const SIEGE: &str = "The chosen Siege mode produced its triggered effect";
const DRAGON: &str = "A Dragon attack resolved a Dragon-specific trigger";
const WARRIOR: &str = "A Warrior triggered token creation or graveyard exile and life gain";

fn object(view: &Observation, id: CardId) -> Option<&ObjectView> {
    view.objects.iter().find(|row| row.id == id)
}

fn exact(view: &Observation, reference: ObjectRef) -> Option<&ObjectView> {
    object(view, reference.card).filter(|row| row.reference == reference)
}

fn creatures(view: &Observation, player: Player) -> impl Iterator<Item = &ObjectView> {
    view.objects.iter().filter(move |row| {
        row.zone == Zone::Battlefield && row.controller == player && row.kinds & CREATURE_KIND != 0
    })
}

fn finished<'a>(
    before: &'a Observation,
    after: &Observation,
    action: &Action,
) -> Option<&'a SpellView> {
    let packet = before.resolving.as_ref().or_else(|| {
        matches!(action, Action::Pass)
            .then(|| before.stack.last())
            .flatten()
    })?;
    (!packet.is_copy
        && after
            .resolving
            .as_ref()
            .is_none_or(|item| item.id != packet.id)
        && after.stack.iter().all(|item| item.id != packet.id))
    .then_some(packet)
}

struct Resolution<'a> {
    before: &'a Observation,
    after: &'a Observation,
    packet: &'a SpellView,
    source: ObjectRef,
    name: &'static str,
}

impl Resolution<'_> {
    fn target(&self) -> Option<(&ObjectView, &ObjectView)> {
        let reference = self.packet.targets.first()?.object?;
        Some((
            exact(self.before, reference)?,
            exact(self.after, reference)?,
        ))
    }

    fn bolster(&self) -> Option<Value> {
        let player = self.packet.controller;
        let amount = match self.name {
            "Abzan Advantage" | "Map the Wastes" => 1,
            "Honor's Reward" | "Abzan Skycaptain" | "Elite Scaleguard" | "Dromoka, the Eternal" => {
                2
            }
            "Dragonscale General" => creatures(self.before, player)
                .filter(|row| row.tapped)
                .count() as u64,
            _ => return None,
        };
        let least = creatures(self.before, player)
            .map(|row| row.toughness)
            .min()?;
        let recipient = creatures(self.before, player).find(|old| {
            amount > 0
                && exact(self.after, old.reference)
                    .is_some_and(|new| new.counters.plus_one == old.counters.plus_one + amount)
        })?;
        assert_eq!(recipient.toughness, least);
        for other in
            creatures(self.before, player).filter(|old| old.reference != recipient.reference)
        {
            if let Some(new) = exact(self.after, other.reference) {
                assert_eq!(other.counters.plus_one, new.counters.plus_one);
            }
        }
        Some(
            json!({"recipient": recipient.reference, "least_toughness": least, "counters": amount}),
        )
    }

    fn ferocious(&self) -> Option<Value> {
        let witness = creatures(self.before, self.packet.controller).find(|row| row.power >= 4)?;
        let result = match self.name {
            "Frontier Mastodon" => {
                let entrant = object(self.after, self.source.card)?;
                if entrant.zone != Zone::Battlefield
                    || entrant.reference == self.source
                    || entrant.counters.plus_one != 1
                {
                    return None;
                }
                json!({"entrant": entrant.reference, "counters": 1})
            }
            "Temur Battle Rage" => {
                let (old, new) = self.target()?;
                if old.keywords.contains(Keywords::TRAMPLE)
                    || !new.keywords.contains(Keywords::TRAMPLE)
                    || !new.keywords.contains(Keywords::DOUBLE_STRIKE)
                {
                    return None;
                }
                json!({"trample_and_double_strike": new.reference})
            }
            "Wild Slash"
                if !self.before.damage_prevention_prohibited
                    && self.after.damage_prevention_prohibited =>
            {
                json!({"prevention_prohibited": true})
            }
            _ => return None,
        };
        Some(json!({"witness": witness.reference, "power": witness.power, "result": result}))
    }

    fn prowess(&self) -> Option<Value> {
        if !matches!(
            self.name,
            "Jeskai Sage" | "Dragon Bell Monk" | "Monastery Mentor" | "Mistfire Adept"
        ) {
            return None;
        }
        let old = exact(self.before, self.source)?;
        let new = exact(self.after, self.source)?;
        let spell = self.after.stack.iter().rev().find(|item| {
            item.kind == StackKind::Spell
                && !item.is_copy
                && item.controller == self.packet.controller
                && item
                    .source_identity()
                    .is_some_and(|(_, card)| !card.is_creature())
                && self.before.stack.iter().any(|prior| prior.id == item.id)
        })?;
        ((new.power, new.toughness) == (old.power + 1, old.toughness + 1)).then(|| json!({
            "spell": spell.id, "power": [old.power, new.power], "toughness": [old.toughness, new.toughness],
        }))
    }

    fn siege(&self) -> Option<Value> {
        let source = exact(self.before, self.source)?;
        let player = self.packet.controller;
        let during = self.before.step;
        if player != self.before.active {
            return None;
        }
        match (self.name, source.entry_choice?, during) {
            ("Citadel Siege", EntryChoiceValue::NamedMode(0), Step::BeginCombat) => {
                let (old, new) = self.target()?;
                (old.controller == player && new.counters.plus_one == old.counters.plus_one + 2)
                    .then(|| json!({"mode": "Khans", "recipient": new.reference, "counters": 2}))
            }
            ("Palace Siege", EntryChoiceValue::NamedMode(1), Step::Upkeep) => {
                let life = |view: &Observation, seat: Player| view.players[seat.index()].life;
                (life(self.after, player) == life(self.before, player) + 2
                    && life(self.after, player.other()) == life(self.before, player.other()) - 2)
                    .then(|| json!({"mode": "Dragons", "drained": 2}))
            }
            ("Outpost Siege", EntryChoiceValue::NamedMode(0), Step::Upkeep) => {
                let permission = self.after.exile_permissions.iter().find(|entry| {
                    entry.player == player
                        && !entry.cast_only
                        && exact(self.before, entry.object).is_none()
                        && exact(self.after, entry.object)
                            .is_some_and(|row| row.zone == Zone::Exile)
                })?;
                Some(json!({"mode": "Khans", "exiled_to_play": permission.object}))
            }
            _ => None,
        }
    }

    fn dragon(&self) -> Option<Value> {
        let player = self.packet.controller;
        let attacker = exact(self.before, self.packet.event_object.as_ref()?.object)?;
        if !attacker.attacking || attacker.controller != player || !attacker.has_subtype("Dragon") {
            return None;
        }
        let result = match self.name {
            "Dromoka, the Eternal" => self.bolster()?,
            "Kolaghan, the Storm's Fury" => {
                let new = exact(self.after, attacker.reference)?;
                if new.power != attacker.power + 1 {
                    return None;
                }
                json!({"power": [attacker.power, new.power]})
            }
            "Silumgar, the Drifting Death" => {
                let old = creatures(self.before, player.other()).find(|old| {
                    exact(self.after, old.reference).is_some_and(|new| {
                        (new.power, new.toughness) == (old.power - 1, old.toughness - 1)
                    })
                })?;
                json!({"weakened": old.reference})
            }
            _ => return None,
        };
        Some(json!({"attacking_dragon": attacker.reference, "result": result}))
    }

    fn warrior(&self) -> Option<Value> {
        let player = self.packet.controller;
        match self.name {
            "Mardu Strike Leader" => {
                let leader = exact(self.before, self.source)?;
                if !leader.attacking || !leader.has_subtype("Warrior") {
                    return None;
                }
                let token = creatures(self.after, player).find(|row| {
                    row.is_token()
                        && row.has_subtype("Warrior")
                        && exact(self.before, row.reference).is_none()
                })?;
                assert_eq!(
                    (token.power, token.toughness, token.colors),
                    (2, 1, colors::BLACK)
                );
                Some(json!({"attacking_warrior": leader.reference, "created": token.reference}))
            }
            "Mardu Woe-Reaper" => {
                let entrant = exact(self.before, self.packet.entering_object?)?;
                let target = self.packet.targets.first()?.object?;
                let old = exact(self.before, target)?;
                let new = object(self.after, target.card)?;
                (entrant.controller == player && entrant.has_subtype("Warrior")
                    && old.zone == Zone::Graveyard && old.card.is_creature()
                    && new.zone == Zone::Exile && new.reference != target
                    && self.after.players[player.index()].life == self.before.players[player.index()].life + 1)
                    .then(|| json!({"entered": entrant.reference, "exiled": new.reference, "life_gained": 1}))
            }
            _ => None,
        }
    }
}

#[derive(Default)]
struct Fate {
    seen: BTreeSet<&'static str>,
    receipts: Vec<Value>,
    manifest_views: BTreeMap<ObjectRef, BTreeSet<Player>>,
    dash_casts: BTreeMap<ObjectRef, (u64, u32)>,
    dash_attackers: BTreeSet<ObjectRef>,
    attempts: BTreeSet<(&'static str, u32, Player)>,
}

impl Fate {
    fn note(
        &mut self,
        coverage: &mut Coverage,
        event: &'static str,
        view: &Observation,
        details: Value,
    ) {
        if self.seen.insert(event) {
            coverage.note(event);
            self.receipts.push(json!({
                "event": event, "turn": view.turn, "step": view.step,
                "revision": view.revision, "viewer": view.viewer, "details": details,
            }));
        }
    }

    fn manifest(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        // Beginning a turn-up payment reveals the physical card to both players.
        // Compare earlier, unrevealed views of one exact permanent across priority passes.
        if let Action::BeginFaceUp { object, .. } = *action {
            self.manifest_views.remove(&object);
            self.attempts.insert((TURN_UP, before.turn, before.viewer));
        }
        if after.outcome.is_none() {
            for face in &after.face_down_permanents {
                if face.cause != FaceDownCause::Manifest {
                    continue;
                }
                let row = exact(after, face.object).unwrap();
                if exact(before, face.object).is_none() {
                    assert_eq!(
                        (row.zone, row.kinds, row.colors),
                        (Zone::Battlefield, CREATURE_KIND, 0)
                    );
                    assert!(row.name.is_empty());
                    if (row.power, row.toughness) == (2, 2) {
                        self.manifest_views.entry(face.object).or_default();
                    }
                }
                if let Some(viewers) = self.manifest_views.get_mut(&face.object) {
                    assert_eq!(face.underlying.is_some(), after.viewer == row.controller);
                    if viewers.insert(after.viewer) && viewers.len() == 2 {
                        self.note(coverage, MANIFEST, after, json!({
                            "object": face.object, "private_viewer": row.controller, "public_viewer": row.controller.other(),
                        }));
                    }
                }
            }
        }
        if let Action::PayFaceUp { payment } = *action
            && let Some(request) = &before.face_up_payment
            && let Some(face) = before
                .face_down_permanents
                .iter()
                .find(|face| face.object == request.object && face.cause == FaceDownCause::Manifest)
            && let Some(new) = exact(after, request.object)
        {
            assert_eq!(face.underlying, Some(new.card));
            assert!(new.card.is_creature());
            assert_eq!(new.zone, Zone::Battlefield);
            assert!(
                !after
                    .face_down_permanents
                    .iter()
                    .any(|face| face.object == new.reference)
            );
            self.note(coverage, TURN_UP, before, json!({
                "creature": new.name, "object": new.reference, "cost": request.cost, "paid": payment,
            }));
        }
    }

    fn delve(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        let Action::PayCosts { payment } = *action else {
            return;
        };
        let Some(choice) = before
            .delve_choice
            .as_ref()
            .filter(|row| !row.selected.is_empty())
        else {
            return;
        };
        let Some(spell) = after.stack.iter().find(|item| {
            item.kind == StackKind::Spell
                && !item.is_copy
                && item
                    .source_identity()
                    .is_some_and(|(object, card)| object == choice.spell && card.has_delve())
        }) else {
            return;
        };
        let paid = payment.into_iter().map(u64::from).sum::<u64>();
        let cast = spell.cast.unwrap();
        assert_eq!(cast.payment, payment);
        assert_eq!(paid + choice.selected.len() as u64, spell.mana_value());
        for &fuel in &choice.selected {
            let old = exact(before, fuel).unwrap();
            assert_eq!((old.owner, old.zone), (cast.caster, Zone::Graveyard));
            let new = object(after, fuel.card).unwrap();
            assert_eq!(new.zone, Zone::Exile);
            assert_ne!(new.reference, fuel);
        }
        self.note(
            coverage,
            DELVE,
            before,
            json!({
                "cast": spell.id, "spell": choice.spell, "mana_value": spell.mana_value(),
                "mana_paid": paid, "exiled_from_graveyard": choice.selected,
            }),
        );
    }

    fn dash(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        packet: &SpellView,
    ) {
        if packet.kind == StackKind::Spell
            && packet
                .cast
                .is_some_and(|cast| cast.method == CastMethod::Dash)
            && let Some((source, _)) = packet.source_identity()
            && let Some(row) =
                object(after, source.card).filter(|row| row.zone == Zone::Battlefield)
        {
            assert_ne!(row.reference, source);
            assert!(row.keywords.contains(Keywords::HASTE));
            assert!(
                after
                    .delayed_returns
                    .iter()
                    .any(|link| link.returning.object == row.reference
                        && link.returning.to_owner_hand)
            );
            self.dash_casts
                .insert(row.reference, (packet.id, after.turn));
        }
        if packet.kind == StackKind::DelayedReturn
            && let Some(link) = packet
                .return_link
                .as_ref()
                .filter(|link| link.to_owner_hand)
            && let Some((cast, turn)) = self.dash_casts.remove(&link.object)
            && self.dash_attackers.contains(&link.object)
            && let Some(entrant) = exact(before, link.object)
        {
            assert_eq!((before.turn, before.step), (turn, Step::End));
            let owner = entrant.owner.index();
            assert_eq!(
                after.players[owner].hand_count,
                before.players[owner].hand_count + 1
            );
            assert!(exact(after, link.object).is_none());
            if let Some(returned) = object(after, entrant.id) {
                assert_eq!((returned.zone, returned.owner), (Zone::Hand, entrant.owner));
            }
            self.note(coverage, DASH, before, json!({
                "cast": cast, "attacker": link.object, "return_trigger": packet.id, "owner": entrant.owner,
            }));
        }
    }
}

impl Mechanics for Fate {
    fn preferred_action(&self, view: &Observation, actions: &[Action]) -> Option<usize> {
        let missing = |event| !self.seen.contains(event);
        let fresh =
            |event| missing(event) && !self.attempts.contains(&(event, view.turn, view.viewer));
        if let Some(entry) = &view.entry_value {
            let mode = match entry.card.name() {
                "Palace Siege" => 1,
                "Outpost Siege" | "Citadel Siege" | "Monastery Siege" => 0,
                _ => return None,
            };
            return actions.iter().position(|action| {
                *action
                    == Action::ChooseEntryValue {
                        value: EntryChoiceValue::NamedMode(mode),
                    }
            });
        }
        if let Some(choice) = view
            .library_selection
            .as_ref()
            .filter(|choice| choice.destination == "manifest")
        {
            let pick = choice
                .remaining
                .iter()
                .filter(|row| row.card.is_creature())
                .min_by_key(|row| row.card.fixed_mana_value())?;
            return actions
                .iter()
                .position(|action| *action == Action::SelectLibrary { card: pick.id });
        }
        if missing(DELVE)
            && let Some(index) = actions.iter().position(|action| {
                matches!(action, Action::BeginDelve | Action::ChooseDelver { .. })
            })
        {
            return Some(index);
        }
        if fresh(TURN_UP)
            && let Some(index) = actions
                .iter()
                .position(|action| matches!(action, Action::BeginFaceUp { .. }))
        {
            return Some(index);
        }
        if actions
            .iter()
            .any(|action| matches!(action, Action::PlayLand { .. }))
        {
            return None;
        }
        // Prefer a tribe's payoff when it can be cast, then let the shared policy handle normal play.
        let preference = |action: &Action| {
            let id = match *action {
                Action::AnnounceDash { object, .. } if view.step == Step::Main1 && fresh(DASH) => {
                    object.card
                }
                Action::AnnounceCast { card }
                | Action::BeginCast { card, .. }
                | Action::Cast { card, .. } => card,
                _ => return None,
            };
            let card = object(view, id)?;
            let dash = matches!(action, Action::AnnounceDash { .. });
            let priority = match card.name {
                "Kolaghan, the Storm's Fury"
                | "Dromoka, the Eternal"
                | "Silumgar, the Drifting Death"
                    if missing(DRAGON) =>
                {
                    5
                }
                "Mardu Strike Leader" if missing(WARRIOR) => 4,
                "Citadel Siege" | "Palace Siege" | "Outpost Siege" if missing(SIEGE) => 3,
                "Write into Being" if missing(TURN_UP) => 3,
                "Frontier Mastodon"
                    if missing(FEROCIOUS)
                        && creatures(view, view.viewer).any(|row| row.power >= 4) =>
                {
                    3
                }
                _ if card.card.has_delve() && missing(DELVE) => 2,
                _ if dash => 1,
                _ => return None,
            };
            Some((priority, dash))
        };
        actions
            .iter()
            .enumerate()
            .filter_map(|(index, action)| preference(action).map(|score| (score, index)))
            .max()
            .map(|(_, index)| index)
    }

    fn record(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        self.manifest(coverage, before, after, action);
        self.delve(coverage, before, after, action);
        if matches!(action, Action::AnnounceDash { .. }) {
            self.attempts.insert((DASH, before.turn, before.viewer));
        }
        if matches!(action, Action::FinishAttackers) {
            for &id in &after.attackers {
                if let Some(row) = object(before, id)
                    && self
                        .dash_casts
                        .get(&row.reference)
                        .is_some_and(|&(_, turn)| turn == before.turn)
                    && row.keywords.contains(Keywords::HASTE)
                {
                    self.dash_attackers.insert(row.reference);
                }
            }
        }
        let Some(packet) = finished(before, after, action) else {
            return;
        };
        self.dash(coverage, before, after, packet);
        let Some((source, card)) = packet.source_identity() else {
            return;
        };
        let result = Resolution {
            before,
            after,
            packet,
            source,
            name: card.name(),
        };
        let mut record = |event, value: Option<Value>| {
            if let Some(details) = value {
                self.note(coverage, event, before, json!({
                    "packet": packet.id, "source": source, "name": card.name(), "result": details,
                }));
            }
        };
        record(BOLSTER, result.bolster());
        if matches!(packet.kind, StackKind::TriggeredAbility { .. }) {
            record(PROWESS, result.prowess());
            record(SIEGE, result.siege());
            record(DRAGON, result.dragon());
            record(WARRIOR, result.warrior());
        } else if packet.kind == StackKind::Spell {
            record(FEROCIOUS, result.ferocious());
        }
    }

    fn receipts(&self) -> Option<&[Value]> {
        Some(&self.receipts)
    }
}

#[test]
fn fate_reforged_complete_games_exercise_its_mechanics() {
    let allowed = members(SET, MEMBERS);
    let workload: Workload = serde_json::from_str(DECKS).unwrap();
    assert_eq!(workload.pairings.len(), 8);
    let mut coverage = WorkloadCoverage::default();
    let mut decks = BTreeSet::new();
    for (index, pair) in workload.pairings.iter().enumerate() {
        decks.extend([&pair.p0, &pair.p1]);
        assert_ne!(pair.p0, pair.p1);
        let starts: BTreeSet<_> = pair
            .runs
            .iter()
            .map(|run| (run.starting_player, run.swap_decks))
            .collect();
        assert_eq!(starts.len(), 4);
        run_pair::<Fate>("frf", &workload, &allowed, index, &mut coverage);
    }
    assert_eq!(decks.len(), 8);
    assert_eq!(coverage.games, 32);
    assert_eq!(coverage.cast_colors, 31);
    assert!(coverage.private_branches > 0);
    for event in [
        MANIFEST, TURN_UP, BOLSTER, DASH, DELVE, FEROCIOUS, PROWESS, SIEGE, DRAGON, WARRIOR,
    ] {
        assert!(
            coverage.events.contains_key(event),
            "missing {event}: {:?}",
            coverage.events
        );
    }
}

#[test]
fn every_fate_reforged_identity_is_supported() {
    let cards = members(SET, MEMBERS);
    assert_eq!(cards.values().collect::<BTreeSet<_>>().len(), MEMBERS);
    for (name, oracle) in cards {
        let card = Card::from_name(&name).unwrap_or_else(|| panic!("missing {name}"));
        assert!(card.is_supported(), "gated {name}");
        assert_eq!(card.info().oracle_id, Some(oracle.as_str()), "{name}");
    }
}
