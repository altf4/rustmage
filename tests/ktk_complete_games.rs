//! Thirty-two Khans of Tarkir games using the shared constructed play and replay checks.
use rustmage::*;
use rustmage_core::cards::{CREATURE_KIND, colors};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

#[path = "support/complete_games.rs"]
mod complete_games;
use complete_games::*;

const SET: &str = include_str!("../data/sets/ktk.json");
const DECKS: &str = include_str!("../data/decks/ktk-set.json");
const MEMBERS: usize = 254;

const MORPH: &str = "An anonymous morph spell resolved as a colorless 2/2";
const PAID: &str = "Paying the printed morph cost turned a creature face up in place";
const REVEAL: &str = "Revealing a matching hand card turned a morph face up in place";
const TURN_TRIGGER: &str = "Turning a morph face up triggered a payoff on that exact event";
const OUTLAST: &str = "Outlast tapped a creature and its counter unlocked a keyword";
const PROWESS: &str = "A prowess trigger boosted its source before the noncreature spell resolved";
const DELVE: &str = "Exiling cards from the caster's graveyard paid only generic mana";
const RAID: &str = "An actual attack enabled a postcombat raid payoff";
const FEROCIOUS: &str = "A creature with power four or greater enabled a ferocious payoff";
const WARRIOR: &str = "A Chief entering boosted another friendly Warrior";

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

fn check_mana(payment: Mana, cost: ManaCost) {
    for (paid, required) in payment.into_iter().zip(cost.colored) {
        assert!(paid >= required);
    }
    assert_eq!(
        payment.iter().sum::<u32>(),
        cost.colored.iter().sum::<u32>() + cost.generic,
    );
}

fn reveal_color(name: &str) -> Option<u8> {
    match name {
        "Watcher of the Roost" => Some(colors::WHITE),
        "Dragon's Eye Savants" => Some(colors::BLUE),
        "Ruthless Ripper" => Some(colors::BLACK),
        "Horde Ambusher" => Some(colors::RED),
        "Temur Charger" => Some(colors::GREEN),
        _ => None,
    }
}

fn morph_price(name: &str) -> ManaCost {
    use ChoiceColor::*;
    match name {
        "Rattleclaw Mystic" => ManaCost::with_symbols(2, &[]),
        "Icefeather Aven" => ManaCost::with_symbols(1, &[Green, Blue]),
        "Mystic of the Hidden Way" => ManaCost::with_symbols(2, &[Blue]),
        "Pine Walker" => ManaCost::with_symbols(4, &[Green]),
        "Sagu Mauler" => ManaCost::with_symbols(3, &[Green, Blue]),
        "Master of Pearls" => ManaCost::with_symbols(3, &[White, White]),
        "Canyon Lurkers" => ManaCost::with_symbols(3, &[Red]),
        "Ainok Tracker" => ManaCost::with_symbols(4, &[Red]),
        "Ashcloud Phoenix" => ManaCost::with_symbols(4, &[Red, Red]),
        _ => panic!("unexpected mana morph {name}"),
    }
}

fn outlast(name: &str) -> Option<(ManaCost, Keywords)> {
    match name {
        "Ainok Bond-Kin" => Some((
            ManaCost::with_symbols(1, &[ChoiceColor::White]),
            Keywords::FIRST_STRIKE,
        )),
        "Abzan Falconer" => Some((ManaCost::WHITE, Keywords::FLYING)),
        "Abzan Battle Priest" => Some((ManaCost::WHITE, Keywords::LIFELINK)),
        "Tuskguard Captain" => Some((ManaCost::GREEN, Keywords::TRAMPLE)),
        _ => None,
    }
}

struct Resolution<'a> {
    before: &'a Observation,
    after: &'a Observation,
    packet: &'a SpellView,
    source: ObjectRef,
    name: &'static str,
}

impl<'a> Resolution<'a> {
    fn finished(before: &'a Observation, after: &'a Observation, action: &Action) -> Option<Self> {
        let packet = before.resolving.as_ref().or_else(|| {
            matches!(action, Action::Pass)
                .then(|| before.stack.last())
                .flatten()
        })?;
        if packet.is_copy
            || after
                .resolving
                .as_ref()
                .is_some_and(|row| row.id == packet.id)
            || after.stack.iter().any(|row| row.id == packet.id)
        {
            return None;
        }
        let (source, card) = packet.source_identity()?;
        Some(Self {
            before,
            after,
            packet,
            source,
            name: card.name(),
        })
    }

    fn entrant(&self) -> Option<&ObjectView> {
        object(self.after, self.source.card)
            .filter(|row| row.zone == Zone::Battlefield && row.reference != self.source)
    }

    fn morph(&self) -> Option<Value> {
        let cast = self.packet.cast?;
        if cast.method != CastMethod::Morph || self.before.viewer == cast.caster {
            return None;
        }
        let hidden = self
            .before
            .face_down_spells
            .iter()
            .find(|face| face.object == self.source)?;
        assert_eq!(
            (hidden.cause, hidden.underlying),
            (FaceDownCause::Morph, None)
        );
        assert_eq!(cast.physical_card, None);
        assert_eq!(self.packet.mana_value(), 0);
        check_mana(cast.payment, ManaCost::with_symbols(3, &[]));
        let body = self.entrant()?;
        let face = self
            .after
            .face_down_permanents
            .iter()
            .find(|face| face.object == body.reference)?;
        assert_eq!(face.cause, FaceDownCause::Morph);
        assert_eq!(face.underlying.is_some(), self.after.viewer == cast.caster);
        assert!(body.name.is_empty());
        assert_eq!((body.kinds, body.colors), (CREATURE_KIND, 0));
        // Secret Plans changes toughness even on the first battlefield view.
        let plans = self
            .after
            .objects
            .iter()
            .filter(|row| {
                row.zone == Zone::Battlefield
                    && row.controller == cast.caster
                    && row.name == "Secret Plans"
            })
            .count() as i128;
        assert_eq!((body.power, body.toughness), (2, 2 + plans));
        (plans == 0).then(|| {
            json!({
                "caster": cast.caster, "opposing_viewer": self.before.viewer,
                "battlefield_viewer": self.after.viewer,
                "payment": cast.payment, "creature": body.reference,
            })
        })
    }

    fn warrior(&self) -> Option<Value> {
        let (power, toughness) = match self.name {
            "Chief of the Edge" => (1, 0),
            "Chief of the Scale" => (0, 1),
            _ => return None,
        };
        let chief = self.entrant()?;
        let mut boosted = Vec::new();
        for seat in [chief.controller, chief.controller.other()] {
            for old in creatures(self.before, seat) {
                let new = exact(self.after, old.reference)?;
                let bonus = if seat == chief.controller && old.has_subtype("Warrior") {
                    boosted.push(old.reference);
                    (power, toughness)
                } else {
                    (0, 0)
                };
                assert_eq!(
                    (new.power, new.toughness),
                    (old.power + bonus.0, old.toughness + bonus.1)
                );
            }
        }
        (!boosted.is_empty()).then(|| {
            json!({
                "chief": chief.reference, "other_warriors": boosted, "bonus": [power, toughness],
            })
        })
    }

    fn prowess(&self) -> Option<Value> {
        if !matches!(
            self.name,
            "Monastery Swiftspear" | "Jeskai Elder" | "Jeskai Windscout" | "Seeker of the Way"
        ) {
            return None;
        }
        let old = exact(self.before, self.source)?;
        let new = exact(self.after, self.source)?;
        let spell = self.after.stack.iter().rev().find(|item| {
            item.kind == StackKind::Spell
                && !item.is_copy
                && item.controller == old.controller
                && item
                    .source_identity()
                    .is_some_and(|(_, card)| !card.is_creature())
                && self.before.stack.iter().any(|row| row.id == item.id)
        })?;
        ((new.power, new.toughness) == (old.power + 1, old.toughness + 1)).then(|| json!({
            "spell": spell.id, "power": [old.power, new.power], "toughness": [old.toughness, new.toughness],
        }))
    }

    fn turn_trigger(&self, turned: &BTreeSet<ObjectRef>) -> Option<Value> {
        let subject = self.packet.event_object.as_ref()?.object;
        if !turned.contains(&subject) {
            return None;
        }
        let seat = self.packet.controller.index();
        let old = &self.before.players[seat];
        let new = &self.after.players[seat];
        let effect = match self.name {
            "Secret Plans" if new.cards_drawn_this_turn == old.cards_drawn_this_turn + 1 => {
                json!({"draw": 1})
            }
            "Trail of Mystery" | "Master of Pearls" => {
                let a = exact(self.before, subject)?;
                let b = exact(self.after, subject)?;
                if (b.power, b.toughness) != (a.power + 2, a.toughness + 2) {
                    return None;
                }
                json!({"boosted": subject, "power": [a.power, b.power], "toughness": [a.toughness, b.toughness]})
            }
            _ if self.source != subject => return None,
            "Watcher of the Roost" if new.life == old.life + 2 => json!({"life_gain": 2}),
            "Ruthless Ripper" => {
                let Target::Player(target) = self.packet.targets.first()?.target else {
                    return None;
                };
                let life = |view: &Observation| view.players[target.index()].life;
                if life(self.after) != life(self.before) - 2 {
                    return None;
                }
                json!({"loss": 2, "target": target})
            }
            "Rattleclaw Mystic" if mana_added(old.mana, new.mana, [0, 1, 0, 1, 1, 0]) => {
                json!({"mana": [old.mana, new.mana]})
            }
            "Temur Charger" => {
                let target = self.packet.targets.first()?.object?;
                if exact(self.before, target)?
                    .keywords
                    .contains(Keywords::TRAMPLE)
                    || !exact(self.after, target)?
                        .keywords
                        .contains(Keywords::TRAMPLE)
                {
                    return None;
                }
                json!({"gained_trample": target})
            }
            _ => return None,
        };
        Some(json!({"turned_up": subject, "effect": effect}))
    }

    fn raid(&self, declarations: &BTreeMap<(u32, Player), Vec<ObjectRef>>) -> Option<Value> {
        let player = self.packet.controller;
        let attackers = declarations.get(&(self.before.turn, player))?;
        let own = player.index();
        let other = player.other().index();
        if attackers.is_empty()
            || self.before.step != Step::Main2
            || !self.before.players[own].attacked_this_turn
        {
            return None;
        }
        let triggered = matches!(self.packet.kind, StackKind::TriggeredAbility { .. });
        let effect = match self.name {
            "War-Name Aspirant" if self.packet.kind == StackKind::Spell => {
                let entrant = self.entrant()?;
                assert_eq!(entrant.counters.plus_one, 1);
                json!({"entered_with_counter": entrant.reference})
            }
            "Mardu Hordechief" if triggered => {
                let token = creatures(self.after, player).find(|row| {
                    row.is_token()
                        && row.has_subtype("Warrior")
                        && row.colors == colors::WHITE
                        && exact(self.before, row.reference).is_none()
                })?;
                json!({"created": token.reference})
            }
            "Mardu Skullhunter"
                if triggered
                    && self.before.players[other].hand_count
                        == self.after.players[other].hand_count + 1 =>
            {
                json!({"discarded": 1})
            }
            "Mardu Warshrieker"
                if triggered
                    && mana_added(
                        self.before.players[own].mana,
                        self.after.players[own].mana,
                        [1, 0, 1, 1, 0, 0],
                    ) =>
            {
                json!({"mana_added": [1, 0, 1, 1, 0, 0]})
            }
            _ => return None,
        };
        Some(json!({"declared_attackers": attackers, "result": effect}))
    }

    fn ferocious(&self) -> Option<Value> {
        let player = self.packet.controller;
        let witness = creatures(self.before, player).find(|row| row.power >= 4)?;
        let result = match self.name {
            "Feed the Clan"
                if self.packet.kind == StackKind::Spell
                    && self.after.players[player.index()].life
                        == self.before.players[player.index()].life + 10 =>
            {
                json!({"gained": 10})
            }
            "Heir of the Wilds"
                if matches!(self.packet.kind, StackKind::TriggeredAbility { .. }) =>
            {
                let old = exact(self.before, self.source)?;
                let new = exact(self.after, self.source)?;
                if !old.attacking
                    || (new.power, new.toughness) != (old.power + 1, old.toughness + 1)
                {
                    return None;
                }
                json!({"attacker": self.source, "power": [old.power, new.power], "toughness": [old.toughness, new.toughness]})
            }
            "Savage Punch" if self.packet.kind == StackKind::Spell => {
                let target = self.packet.targets.first()?.object?;
                let old = exact(self.before, target)?;
                let new = exact(self.after, target)?;
                if old.controller != player
                    || (new.power, new.toughness) != (old.power + 2, old.toughness + 2)
                {
                    return None;
                }
                json!({"fighter": target, "power": [old.power, new.power], "toughness": [old.toughness, new.toughness]})
            }
            _ => return None,
        };
        Some(json!({"witness": witness.reference, "power": witness.power, "result": result}))
    }
}

fn mana_added(old: Mana, new: Mana, added: Mana) -> bool {
    old.into_iter()
        .zip(new)
        .zip(added)
        .all(|((a, b), n)| a + n == b)
}

#[derive(Default)]
struct Khans {
    seen: BTreeSet<&'static str>,
    receipts: Vec<Value>,
    attempts: BTreeSet<(&'static str, u32, Player)>,
    declarations: BTreeMap<(u32, Player), Vec<ObjectRef>>,
    turned: BTreeSet<ObjectRef>,
    outlasting: BTreeMap<u64, Mana>,
}

impl Khans {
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

    fn turn_up(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        let reference = match *action {
            Action::PayFaceUp { .. } => before.face_up_payment.as_ref().unwrap().object,
            Action::TurnFaceUpRevealing { object, .. } => object,
            _ => return,
        };
        let Some(hidden) = before
            .face_down_permanents
            .iter()
            .find(|face| face.object == reference && face.cause == FaceDownCause::Morph)
        else {
            // Ashcloud Phoenix can also return face down without being cast.
            return;
        };
        let Some(new) = exact(after, reference) else {
            return;
        };
        assert_eq!(hidden.underlying, Some(new.card));
        assert_eq!(
            (new.zone, new.controller),
            (Zone::Battlefield, before.viewer)
        );
        assert!(
            after
                .face_down_permanents
                .iter()
                .all(|face| face.object != reference)
        );
        self.turned.insert(reference);
        match *action {
            Action::PayFaceUp { payment } => {
                let cost = morph_price(new.name);
                assert_eq!(before.face_up_payment.as_ref().unwrap().cost, cost);
                check_mana(payment, cost);
                self.note(
                    coverage,
                    PAID,
                    before,
                    json!({
                        "creature": new.name, "permanent": reference, "cost": cost, "paid": payment,
                    }),
                );
            }
            Action::TurnFaceUpRevealing { reveal, .. } => {
                let card = exact(before, reveal).unwrap();
                assert_eq!((card.zone, card.owner), (Zone::Hand, before.viewer));
                assert_ne!(card.colors & reveal_color(new.name).unwrap(), 0);
                assert!(after.known_hand.contains(&reveal));
                assert_eq!(exact(after, reveal).unwrap().zone, Zone::Hand);
                assert!(after.zone_reveals.iter().any(|row| {
                    row.card == card.card && row.owner == before.viewer && row.from == Zone::Hand
                }));
                assert_eq!(
                    before.players[before.viewer.index()].mana,
                    after.players[before.viewer.index()].mana
                );
                self.note(coverage, REVEAL, before, json!({
                    "creature": new.name, "permanent": reference, "revealed": reveal, "name": card.name,
                }));
            }
            _ => unreachable!(),
        }
    }

    fn delve(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        payment: Mana,
    ) {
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
        let cast = spell.cast.unwrap();
        assert_eq!(cast.payment, payment);
        let (_, card) = spell.source_identity().unwrap();
        let (colored, generic) = card.cost();
        let exiled = u32::try_from(choice.selected.len()).unwrap();
        check_mana(
            payment,
            ManaCost {
                colored,
                generic: generic.checked_sub(exiled).unwrap(),
            },
        );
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
                "cast": spell.id, "spell": card.name(), "mana_value": spell.mana_value(),
                "paid": payment, "exiled_from_graveyard": choice.selected,
            }),
        );
    }

    fn record_actions(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        let attempt = match *action {
            Action::AnnounceMorph { .. } => Some(MORPH),
            Action::BeginMorphFaceUp { .. } => Some(PAID),
            Action::AnnounceActivate { card, .. }
            | Action::BeginActivate { card, .. }
            | Action::Activate { card, .. }
                if object(before, card).is_some_and(|row| outlast(row.name).is_some()) =>
            {
                assert_eq!(before.active, before.viewer);
                assert!(matches!(before.step, Step::Main1 | Step::Main2));
                assert!(before.stack.is_empty());
                assert!(!object(before, card).unwrap().tapped);
                Some(OUTLAST)
            }
            _ => None,
        };
        if let Some(key) = attempt {
            self.attempts.insert((key, before.turn, before.viewer));
        }
        if *action == Action::FinishAttackers {
            let declared = before
                .attack_declarations
                .iter()
                .map(|a| object(before, a.card).unwrap().reference)
                .collect();
            self.declarations
                .insert((before.turn, before.viewer), declared);
        }
        self.turn_up(coverage, before, after, action);
        if let Action::PayCosts { payment } | Action::Activate { payment, .. } = *action {
            self.delve(coverage, before, after, payment);
            for item in &after.stack {
                if matches!(item.kind, StackKind::ActivatedAbility { .. })
                    && !item.is_copy
                    && match *action {
                        Action::PayCosts { .. } => before
                            .announcing
                            .as_ref()
                            .is_some_and(|proposal| proposal.id == item.id),
                        _ => before.stack.iter().all(|prior| prior.id != item.id),
                    }
                    && let Some((source, card)) = item.source_identity()
                    && let Some((price, _)) = outlast(card.name())
                {
                    check_mana(payment, price);
                    assert!(exact(after, source).unwrap().tapped);
                    self.outlasting.insert(item.id, payment);
                }
            }
        }
    }

    fn counter_grant(&self, result: &Resolution<'_>) -> Option<Value> {
        let payment = self.outlasting.get(&result.packet.id)?;
        let old = exact(result.before, result.source)?;
        let new = exact(result.after, result.source)?;
        let (_, keyword) = outlast(result.name)?;
        if old.counters.plus_one != 0 || old.keywords.contains(keyword) {
            return None;
        }
        let scales = result
            .before
            .objects
            .iter()
            .filter(|row| {
                row.zone == Zone::Battlefield
                    && row.controller == old.controller
                    && row.name == "Hardened Scales"
            })
            .count() as u64;
        assert_eq!(new.counters.plus_one, 1 + scales);
        assert!(new.keywords.contains(keyword));
        Some(json!({"paid": payment, "counters": new.counters.plus_one, "keyword": keyword}))
    }
}

impl Mechanics for Khans {
    fn preferred_action(&self, view: &Observation, actions: &[Action]) -> Option<usize> {
        let missing = |event| !self.seen.contains(event);
        let unused = |event| !self.attempts.contains(&(event, view.turn, view.viewer));
        if missing(DELVE)
            && let Some(index) = actions
                .iter()
                .position(|a| matches!(a, Action::BeginDelve | Action::ChooseDelver { .. }))
        {
            return Some(index);
        }
        if actions.iter().any(|a| matches!(a, Action::PlayLand { .. })) {
            return None;
        }
        let own = || creatures(view, view.viewer);
        let big = own().any(|row| row.power >= 4);
        let attacked = view.players[view.viewer.index()].attacked_this_turn;
        let can_attack = view.active == view.viewer
            && view.step == Step::Main1
            && own().any(|row| {
                !row.tapped && (!row.summoning_sick || row.keywords.contains(Keywords::HASTE))
            });
        // Reserve the price of a raid creature until an actual declaration.
        let mut wait_for_combat = false;
        let mut score = |action: &Action| {
            let id = match *action {
                Action::TurnFaceUpRevealing { .. } if missing(REVEAL) => return Some(12),
                Action::BeginMorphFaceUp { .. } if missing(PAID) && unused(PAID) => {
                    return Some(11);
                }
                Action::AnnounceMorph { card } if unused(MORPH) => {
                    let row = object(view, card)?;
                    if let Some(color) = reveal_color(row.name) {
                        if missing(REVEAL)
                            && view.objects.iter().any(|other| {
                                other.zone == Zone::Hand
                                    && other.owner == view.viewer
                                    && other.id != card
                                    && other.colors & color != 0
                            })
                        {
                            return Some(10);
                        }
                    } else if missing(PAID) {
                        return Some(9);
                    }
                    return missing(MORPH).then_some(8);
                }
                Action::AnnounceActivate { card, .. }
                | Action::BeginActivate { card, .. }
                | Action::Activate { card, .. }
                    if missing(OUTLAST) && unused(OUTLAST) =>
                {
                    let row = object(view, card)?;
                    return (row.counters.plus_one == 0 && outlast(row.name).is_some())
                        .then_some(8);
                }
                Action::AnnounceCast { card }
                | Action::BeginCast { card, .. }
                | Action::Cast { card, .. } => card,
                _ => return None,
            };
            let row = object(view, id)?;
            match row.name {
                "War-Name Aspirant" | "Mardu Hordechief" | "Mardu Skullhunter"
                | "Mardu Warshrieker"
                    if missing(RAID) =>
                {
                    wait_for_combat |= can_attack;
                    attacked.then_some(7)
                }
                "Valley Dasher" | "Monastery Swiftspear"
                    if missing(RAID) && view.step == Step::Main1 =>
                {
                    Some(6)
                }
                "Feed the Clan" | "Savage Punch" if big && missing(FEROCIOUS) => Some(7),
                "Alpine Grizzly"
                | "Summit Prowler"
                | "Savage Knuckleblade"
                | "Bear's Companion"
                    if !big && missing(FEROCIOUS) =>
                {
                    Some(6)
                }
                "Chief of the Edge" | "Chief of the Scale"
                    if missing(WARRIOR) && own().any(|row| row.has_subtype("Warrior")) =>
                {
                    Some(6)
                }
                "Mardu Hateblade" if missing(WARRIOR) => Some(5),
                "Taigam's Scheming" | "Bitter Revelation" if missing(DELVE) => Some(4),
                _ if row.card.has_delve() && missing(DELVE) => Some(6),
                _ if missing(OUTLAST) && outlast(row.name).is_some() => Some(5),
                _ => None,
            }
        };
        let best = actions
            .iter()
            .enumerate()
            .filter_map(|(i, action)| score(action).map(|value| (value, i)))
            .max()
            .map(|(_, index)| index);
        if best.is_none() && wait_for_combat {
            return actions.iter().position(|a| *a == Action::Pass);
        }
        best
    }

    fn record(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        self.record_actions(coverage, before, after, action);
        let Some(result) = Resolution::finished(before, after, action) else {
            return;
        };
        let event = match result.packet.kind {
            StackKind::Spell => result
                .morph()
                .map(|v| (MORPH, v))
                .or_else(|| result.warrior().map(|v| (WARRIOR, v))),
            StackKind::TriggeredAbility { .. } => result
                .prowess()
                .map(|v| (PROWESS, v))
                .or_else(|| result.turn_trigger(&self.turned).map(|v| (TURN_TRIGGER, v))),
            StackKind::ActivatedAbility { .. } => self.counter_grant(&result).map(|v| (OUTLAST, v)),
            _ => None,
        }
        .or_else(|| result.raid(&self.declarations).map(|v| (RAID, v)))
        .or_else(|| result.ferocious().map(|v| (FEROCIOUS, v)));
        if let Some((event, details)) = event {
            self.note(coverage, event, before, json!({
                "packet": result.packet.id, "source": result.source, "name": result.name, "result": details,
            }));
        }
    }

    fn receipts(&self) -> Option<&[Value]> {
        Some(&self.receipts)
    }
}

#[test]
fn khans_of_tarkir_complete_games_exercise_its_mechanics() {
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
        run_pair::<Khans>("ktk", &workload, &allowed, index, &mut coverage);
    }
    assert_eq!(decks.len(), 8);
    assert_eq!(coverage.games, 32);
    assert_eq!(coverage.cast_colors, colors::ALL);
    assert!(coverage.private_branches > 0);
    for event in [
        MORPH,
        PAID,
        REVEAL,
        TURN_TRIGGER,
        OUTLAST,
        PROWESS,
        DELVE,
        RAID,
        FEROCIOUS,
        WARRIOR,
    ] {
        assert!(
            coverage.events.contains_key(event),
            "missing {event}: {:?}",
            coverage.events
        );
    }
}

#[test]
fn every_khans_of_tarkir_identity_is_supported() {
    let cards = members(SET, MEMBERS);
    assert_eq!(cards.values().collect::<BTreeSet<_>>().len(), MEMBERS);
    for (name, oracle) in cards {
        let card = Card::from_name(&name).unwrap_or_else(|| panic!("missing {name}"));
        assert!(card.is_supported(), "gated {name}");
        assert_eq!(card.info().oracle_id, Some(oracle.as_str()), "{name}");
    }
}
