//! Play deterministic Theros games and check the rule outcomes found in their public histories.
use rustmage::*;
use rustmage_core::cards::{CREATURE_KIND, ENCHANTMENT_KIND, colors};
use serde_json::{Value, json};
use std::collections::BTreeSet;

#[path = "support/complete_games.rs"]
mod complete_games;
use complete_games::*;

const SET: &str = include_str!("../data/sets/ths.json");
const DECKS: &str = include_str!("../data/decks/ths-set.json");
const MEMBERS: usize = 234;

const HEROIC: &str =
    "A heroic trigger added a counter before the spell targeting the hero resolved";
const BESTOW: &str = "A bestowed Aura attached and increased its host's power and toughness";
const ORDEAL: &str = "An attacking creature received a counter from an Ordeal";
const COMPLETE: &str = "An Ordeal sacrificed itself once its bearer reached three counters";
const SCRY: &str = "A tapped Temple let its controller scry one";
const DEVOTION: &str = "A creature's entry ability used its controller's current devotion";
const MONSTROUS: &str = "A creature became monstrous and received counters";
const GOD: &str = "A God changed creature status as devotion crossed five";
const REMOVAL: &str = "A removal spell sent the opposing creature to its graveyard";
const EIDOLON: &str = "A bestowed Aura became a creature when its bearer left play";

fn object(view: &Observation, id: CardId) -> Option<&ObjectView> {
    view.objects.iter().find(|row| row.id == id)
}

fn exact(view: &Observation, reference: ObjectRef) -> Option<&ObjectView> {
    object(view, reference.card).filter(|row| row.reference == reference)
}

fn own(view: &Observation) -> impl Iterator<Item = &ObjectView> {
    view.objects
        .iter()
        .filter(|row| row.controller == view.viewer && row.zone == Zone::Battlefield)
}

fn heroic(name: &str) -> bool {
    matches!(
        name,
        "Favored Hoplite" | "Phalanx Leader" | "Wingsteed Rider" | "Centaur Battlemaster"
    )
}

fn removal(name: &str) -> Option<i128> {
    match name {
        "Hero's Downfall" => Some(i128::MAX),
        "Pharika's Cure" | "Magma Jet" => Some(2),
        "Lightning Strike" => Some(3),
        _ => None,
    }
}

fn devotion(view: &Observation, player: Player, color: usize) -> u64 {
    view.objects
        .iter()
        .filter(|o| o.controller == player && o.zone == Zone::Battlefield)
        .map(|o| u64::from(o.card.cost().0[color]))
        .sum()
}

fn god_color(name: &str) -> Option<usize> {
    Some(match name {
        "Heliod, God of the Sun" => 0,
        "Thassa, God of the Sea" => 1,
        "Purphoros, God of the Forge" => 3,
        "Nylea, God of the Hunt" => 4,
        _ => return None,
    })
}

fn paid(payment: Mana, cost: ManaCost) {
    assert!(
        payment
            .into_iter()
            .zip(cost.colored)
            .all(|(paid, due)| paid >= due)
    );
    assert_eq!(
        payment.iter().sum::<u32>(),
        cost.colored.iter().sum::<u32>() + cost.generic
    );
}

struct Resolution<'a> {
    before: &'a Observation,
    after: &'a Observation,
    packet: &'a SpellView,
    source: ObjectRef,
    name: &'static str,
}

impl<'a> Resolution<'a> {
    fn completed(before: &'a Observation, after: &'a Observation, action: &Action) -> Option<Self> {
        let packet = before.resolving.as_ref().or_else(|| {
            matches!(action, Action::Pass)
                .then(|| before.stack.last())
                .flatten()
        })?;
        if packet.is_copy
            || after
                .stack
                .iter()
                .chain(after.resolving.as_ref())
                .any(|new| new.id == packet.id)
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

    fn bestow(&self) -> Option<Value> {
        let cast = self.packet.cast?;
        if cast.face != CastFace::Bestow {
            return None;
        }
        let host = self.packet.targets.first()?.object?;
        let old = exact(self.before, host)?;
        let new = exact(self.after, host)?;
        let aura =
            object(self.after, self.source.card).filter(|row| row.zone == Zone::Battlefield)?;
        let parent = self.packet.source_identity()?.1.bestow_parent()?;
        let (power, toughness) = match parent.name() {
            "Hopeful Eidolon" | "Baleful Eidolon" => (1, 1),
            "Leafcrown Dryad" | "Observant Alseid" | "Nimbus Naiad" => (2, 2),
            "Heliod's Emissary" => (3, 3),
            "Celestial Archon" => (4, 4),
            _ => return None,
        };
        paid(cast.payment, parent.bestow()?.1);
        assert_ne!(aura.reference, self.source);
        assert_eq!(aura.attached_to, Some(host));
        assert!(aura.has_subtype("Aura"));
        assert_eq!(
            aura.kinds & (ENCHANTMENT_KIND | CREATURE_KIND),
            ENCHANTMENT_KIND
        );
        assert_eq!(
            (new.power, new.toughness),
            (old.power + power, old.toughness + toughness)
        );
        Some(
            json!({"aura":aura.reference,"physical":parent.name(),"host":host,"bonus":[power,toughness],"mana":cast.payment}),
        )
    }

    fn heroic(&self) -> Option<Value> {
        if !heroic(self.name) || !self.packet.targets.is_empty() {
            return None;
        }
        let old = exact(self.before, self.source)?;
        let new = exact(self.after, self.source)?;
        let triggering_spell = self.packet.event_object.as_ref()?.object;
        let spell = self.after.stack.iter().find(|item| {
            item.kind == StackKind::Spell
                && !item.is_copy
                && item
                    .source_identity()
                    .is_some_and(|(id, _)| id == triggering_spell)
                && item
                    .cast
                    .is_some_and(|cast| cast.caster == self.packet.controller)
                && item
                    .targets
                    .iter()
                    .any(|target| target.object == Some(self.source))
                && self.before.stack.iter().any(|old| old.id == item.id)
        })?;
        let amount = if self.name == "Centaur Battlemaster" {
            3
        } else {
            1
        };
        assert_eq!(new.counters.plus_one, old.counters.plus_one + amount);
        Some(json!({"trigger":self.source,"spell":spell.id,"added":amount}))
    }

    fn ordeal(&self) -> Option<(&'static str, Value)> {
        if !self.name.starts_with("Ordeal of ") {
            return None;
        }
        let aura = exact(self.before, self.source)?;
        let host = aura.attached_to?;
        let old = exact(self.before, host)?;
        let new = exact(self.after, host)?;
        if self.before.step != Step::Attackers || !self.before.attackers.contains(&host.card) {
            return None;
        }
        let counters = new.counters.plus_one;
        assert_eq!(counters, old.counters.plus_one + 1);
        let result = object(self.after, self.source.card)?;
        let seat = aura.controller.index();
        let previous = self.before.players[seat].permanents_sacrificed_this_turn;
        let current = self.after.players[seat].permanents_sacrificed_this_turn;
        let event = if counters >= 3 {
            assert_eq!(result.zone, Zone::Graveyard);
            assert_ne!(result.reference, self.source);
            assert_eq!(current, previous + 1);
            COMPLETE
        } else {
            assert_eq!(result.zone, Zone::Battlefield);
            assert_eq!(result.reference, self.source);
            assert_eq!(result.attached_to, Some(host));
            assert_eq!(current, previous);
            ORDEAL
        };
        Some((
            event,
            json!({"bearer":host,"aura":self.source,"before":old.counters.plus_one,"after":counters,"zone":result.zone,"sacrifices":current-previous}),
        ))
    }

    fn devotion_damage(&self) -> Option<Value> {
        let color = match self.name {
            "Gray Merchant of Asphodel" => 2,
            "Fanatic of Mogis" => 3,
            _ => return None,
        };
        let controller = self.packet.controller;
        let own = controller.index();
        let opponent = controller.other().index();
        let count = devotion(self.before, controller, color);
        if count == 0 {
            return None;
        }
        let loss = self.before.players[opponent].life - self.after.players[opponent].life;
        assert_eq!(loss, i128::from(count));
        if color == 2 {
            assert_eq!(
                self.after.players[own].life - self.before.players[own].life,
                loss
            );
        }
        Some(json!({"devotion":count,"opponent":opponent,"life_lost":loss}))
    }

    fn monstrous(&self) -> Option<Value> {
        let added = match self.name {
            "Nessian Asp" => 4,
            "Fleecemane Lion" => 1,
            "Polukranos, World Eater" => u64::from(self.packet.x?),
            _ => return None,
        };
        let old = exact(self.before, self.source)?;
        let new = exact(self.after, self.source)?;
        if old.monstrous || added == 0 {
            return None;
        }
        assert!(new.monstrous);
        assert_eq!(new.counters.plus_one, old.counters.plus_one + added);
        assert_eq!(new.power, old.power + i128::from(added));
        assert_eq!(new.toughness, old.toughness + i128::from(added));
        if self.name == "Fleecemane Lion" {
            assert!(new.keywords.contains(Keywords::INDESTRUCTIBLE));
            assert!(new.keywords.contains(Keywords::HEXPROOF));
        }
        Some(json!({"creature":self.source,"added":added,"current_power":new.power}))
    }

    fn removed(&self) -> Option<Value> {
        removal(self.name)?;
        let target = self.packet.targets.first()?.object?;
        let old = exact(self.before, target)?;
        let new = object(self.after, target.card)?;
        if old.zone != Zone::Battlefield
            || !old.is_creature()
            || old.controller == self.packet.controller
            || new.zone != Zone::Graveyard
        {
            return None;
        }
        assert_ne!(new.reference, old.reference);
        Some(json!({"creature":target,"name":old.name,"graveyard":new.reference}))
    }
}

#[derive(Default)]
struct Theros {
    seen: BTreeSet<&'static str>,
    receipts: Vec<Value>,
    mulligans: [u8; 2],
}

impl Theros {
    fn note(
        &mut self,
        coverage: &mut Coverage,
        event: &'static str,
        before: &Observation,
        details: Value,
    ) {
        if self.seen.insert(event) {
            coverage.note(event);
            self.receipts
                .push(json!({"event":event,"turn":before.turn,"step":before.step,
                "revision":before.revision,"viewer":before.viewer,"details":details}));
        }
    }

    fn scry(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        let Action::ArrangeLibrary { card, destination } = *action else {
            return;
        };
        let Some((reference, source)) = before
            .resolving
            .as_ref()
            .and_then(SpellView::source_identity)
        else {
            return;
        };
        if !matches!(source.name(), "Temple of Triumph" | "Temple of Mystery") {
            return;
        }
        let Some(temple) = exact(before, reference) else {
            return;
        };
        assert!(temple.tapped && temple.entered_this_turn);
        let choice = before.library_choice.as_ref().unwrap();
        assert!(!choice.surveil);
        assert_eq!(choice.remaining.len(), 1);
        assert_eq!(choice.remaining[0].id, card);
        assert!(matches!(
            destination,
            LibraryDestination::Top | LibraryDestination::Bottom
        ));
        let p = before.viewer.index();
        assert!(after.players[p].scried_or_surveilled_this_turn);
        assert_eq!(
            before.players[p].library_count,
            after.players[p].library_count
        );
        assert!(after.library_choice.is_none());
        if after.viewer == before.viewer && destination == LibraryDestination::Top {
            assert_eq!(
                after.known_library_top[p].unwrap().card,
                choice.remaining[0].card
            );
        }
        self.note(
            coverage,
            SCRY,
            before,
            json!({"temple":reference,"name":source.name(),"destination":destination}),
        );
    }

    fn changing_types(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
    ) {
        for old in before
            .objects
            .iter()
            .filter(|o| o.zone == Zone::Battlefield)
        {
            let Some(new) = exact(after, old.reference) else {
                continue;
            };
            if !self.seen.contains(GOD)
                && let Some(color) = god_color(old.name)
                && old.is_creature() != new.is_creature()
            {
                let from = devotion(before, old.controller, color);
                let to = devotion(after, new.controller, color);
                assert_eq!(old.is_creature(), from >= 5);
                assert_eq!(new.is_creature(), to >= 5);
                self.note(coverage,GOD,before,json!({"source":old.reference,"name":old.name,"before":from,"after":to,"creature":new.is_creature()}));
            }
            if !self.seen.contains(EIDOLON)
                && let Some(host) = old.attached_to
                && old.has_subtype("Aura")
                && new.card.bestow().is_some()
                && new.is_creature()
                && exact(after, host).is_none()
            {
                assert!(!old.is_creature());
                assert!(new.attached_to.is_none() && !new.has_subtype("Aura"));
                assert_ne!(new.kinds & ENCHANTMENT_KIND, 0);
                self.note(
                    coverage,
                    EIDOLON,
                    before,
                    json!({"aura":old.reference,"name":new.name,"bearer":host}),
                );
            }
        }
    }
}

impl Mechanics for Theros {
    fn preferred_action(&self, view: &Observation, actions: &[Action]) -> Option<usize> {
        let missing = |event| !self.seen.contains(event);
        let hand = || {
            view.objects
                .iter()
                .filter(|row| row.zone == Zone::Hand && row.owner == view.viewer)
        };
        if let Some(index) = actions.iter().position(|a| *a == Action::Mulligan) {
            let used = self.mulligans[view.viewer.index()];
            let lands = hand().filter(|row| row.card.is_land()).count();
            return ((used < 2 && lands < 2) || (used < 4 && lands == 0)).then_some(index);
        }
        if actions
            .iter()
            .any(|action| matches!(action, Action::Bottom { .. }))
        {
            return actions
                .iter()
                .enumerate()
                .filter_map(|(index, action)| {
                    let Action::Bottom { card } = *action else {
                        return None;
                    };
                    let row = object(view, card)?;
                    (!row.card.is_land()).then_some((row.card.fixed_mana_value(), index))
                })
                .max()
                .map(|(_, i)| i);
        }
        if let Some(choice) = &view.library_choice
            && !choice.surveil
            && choice.remaining.len() == 1
        {
            let card = &choice.remaining[0];
            let needs_land = own(view).filter(|row| row.card.is_land()).count()
                + hand().filter(|row| row.card.is_land()).count()
                < 5;
            let destination = if card.card.is_land() == needs_land {
                LibraryDestination::Top
            } else {
                LibraryDestination::Bottom
            };
            return actions.iter().position(|a| {
                *a == Action::ArrangeLibrary {
                    card: card.id,
                    destination,
                }
            });
        }
        if actions.iter().any(|a| matches!(a, Action::PlayLand { .. })) {
            return None;
        }
        let own_count = own(view).filter(|row| row.is_creature()).count();
        let has_hero = own(view).any(|row| heroic(row.name));

        let own_main = view.active == view.viewer
            && matches!(view.step, Step::Main1 | Step::Main2)
            && view.stack.is_empty()
            && view.announcing.is_none();
        let score = |action: &Action| -> Option<u64> {
            let id = match *action {
                Action::AnnouncePrintedManaAlternative {
                    face: CastFace::Bestow,
                    ..
                } if own_count > 0 && missing(BESTOW) => return Some(100),
                Action::ChooseTarget {
                    target: Target::Card(id),
                } => {
                    let row = object(view, id)?;
                    let packet = view.announcing.as_ref()?;
                    let (_, card) = packet.source_identity()?;
                    if packet.kind != StackKind::Spell {
                        return None;
                    }
                    if let Some(damage) = removal(card.name()) {
                        return (row.controller != view.viewer)
                            .then_some(if row.toughness <= damage { 99 } else { 63 });
                    }
                    if card.name() == "Voyage's End" {
                        return (row.controller != view.viewer).then_some(80);
                    }
                    if row.controller == view.viewer
                        && (card.bestow_parent().is_some()
                            || card.name().starts_with("Ordeal of ")
                            || matches!(
                                card.name(),
                                "Aqueous Form"
                                    | "Titan's Strength"
                                    | "Coordinated Assault"
                                    | "Triton Tactics"
                                    | "Savage Surge"
                            ))
                    {
                        return Some(if heroic(row.name) && missing(HEROIC) {
                            99
                        } else {
                            77
                        });
                    }
                    return None;
                }
                Action::AnnounceActivate { card, .. } | Action::Activate { card, .. }
                    if own_main && missing(MONSTROUS) =>
                {
                    let row = object(view, card)?;
                    return (!row.monstrous
                        && matches!(
                            row.name,
                            "Fleecemane Lion" | "Nessian Asp" | "Polukranos, World Eater"
                        )
                        && (row.name != "Polukranos, World Eater"
                            || own(view).filter(|o| o.card.is_land() && !o.tapped).count() >= 3))
                        .then_some(98);
                }
                Action::ChooseX { value } if value > 0 && value <= 4 => {
                    return Some(70 + u64::from(value));
                }
                // Let the staged announcement reach the target scoring above.
                // Direct casts with pooled mana already encode a target.
                Action::AnnounceCast { card }
                | Action::BeginCast { card, .. }
                | Action::Cast {
                    card, target: None, ..
                } => card,
                _ => return None,
            };
            let row = object(view, id)?;
            match row.name {
                "Gray Merchant of Asphodel" | "Fanatic of Mogis" if missing(DEVOTION) => Some(94),
                "Fleecemane Lion" | "Polukranos, World Eater" | "Nessian Asp"
                    if missing(MONSTROUS) =>
                {
                    Some(91)
                }
                name if name.starts_with("Ordeal of ") && own_count > 0 && missing(COMPLETE) => {
                    Some(95)
                }
                name if heroic(name) && !has_hero && missing(HEROIC) => Some(86),
                name if god_color(name).is_some()
                    && missing(GOD)
                    && !own(view).any(|permanent| permanent.name == name) =>
                {
                    Some(89)
                }
                name if removal(name).is_some_and(|damage| {
                    view.objects.iter().any(|o| {
                        o.zone == Zone::Battlefield
                            && o.controller != view.viewer
                            && o.is_creature()
                            && o.toughness <= damage
                    })
                }) && missing(REMOVAL) =>
                {
                    Some(97)
                }
                _ if row.card.is_creature() => Some(60 + row.card.fixed_mana_value()),
                _ => None,
            }
        };
        actions
            .iter()
            .enumerate()
            .filter_map(|(index, action)| score(action).map(|value| (value, index)))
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
        if *action == Action::Mulligan {
            self.mulligans[before.viewer.index()] += 1;
        }
        if let Some(outcome) = after.outcome {
            assert!(after.actor.is_none() && after.actions.is_empty());
            // These decks can win by life loss or an empty-library draw.
            // No concessions, poison or alternate win conditions are used.
            let can_lose = |player: Player| {
                let state = &after.players[player.index()];
                state.life <= 0 || state.library_count == 0
            };
            match outcome {
                Outcome::Winner(winner) => {
                    assert!(after.players[winner.index()].life > 0);
                    assert!(can_lose(winner.other()));
                }
                Outcome::Draw => assert!(can_lose(Player::P0) && can_lose(Player::P1)),
            }
        }
        self.scry(coverage, before, after, action);
        self.changing_types(coverage, before, after);
        let Some(result) = Resolution::completed(before, after, action) else {
            return;
        };
        let event = match result.packet.kind {
            StackKind::Spell => result
                .bestow()
                .map(|v| (BESTOW, v))
                .or_else(|| result.removed().map(|v| (REMOVAL, v))),
            StackKind::TriggeredAbility { .. } => result
                .heroic()
                .map(|v| (HEROIC, v))
                .or_else(|| result.ordeal())
                .or_else(|| result.devotion_damage().map(|v| (DEVOTION, v))),
            StackKind::ActivatedAbility { .. } => result.monstrous().map(|v| (MONSTROUS, v)),
            _ => None,
        };
        if let Some((event, details)) = event {
            self.note(coverage,event,before,json!({"source":result.source,"name":result.name,"packet":result.packet.id,"result":details}));
        }
    }

    fn receipts(&self) -> Option<&[Value]> {
        Some(&self.receipts)
    }
}

#[test]
fn theros_complete_games_exercise_its_mechanics() {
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
        run_pair::<Theros>("ths", &workload, &allowed, index, &mut coverage);
    }
    assert_eq!(decks.len(), 8);
    assert_eq!(coverage.games, 32);
    assert_eq!(coverage.cast_colors, colors::ALL);
    assert!(coverage.private_branches > 0);
    for event in [
        HEROIC, BESTOW, SCRY, ORDEAL, COMPLETE, DEVOTION, MONSTROUS, GOD, REMOVAL, EIDOLON,
    ] {
        assert!(
            coverage.events.contains_key(event),
            "missing {event}: {:?}",
            coverage.events
        );
    }
}

#[test]
fn every_theros_identity_is_supported() {
    let cards = members(SET, MEMBERS);
    assert_eq!(cards.values().collect::<BTreeSet<_>>().len(), MEMBERS);
    for (name, oracle) in cards {
        let card = Card::from_name(&name).unwrap_or_else(|| panic!("missing {name}"));
        assert!(card.is_supported(), "gated {name}");
        assert_eq!(card.info().oracle_id, Some(oracle.as_str()), "{name}");
    }
}
