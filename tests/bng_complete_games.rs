//! Deterministic games between eight Born of the Gods decks using public game evidence.
use rustmage::*;
use rustmage_core::cards::{CREATURE_KIND, ENCHANTMENT_KIND, colors};
use serde_json::{Value, json};
use std::collections::BTreeSet;

#[path = "support/complete_games.rs"]
mod complete_games;
use complete_games::*;

const SET: &str = include_str!("../data/sets/bng.json");
const DECKS: &str = include_str!("../data/decks/bng-set.json");
const MEMBERS: usize = 165;

const TEMPLE: &str = "A tapped Temple let its controller scry one";
const DRUM: &str = "Springleaf Drum tapped a creature for colored mana";
const INSPIRED: &str = "Untapping an inspired creature triggered its ability";
const HEROIC: &str = "Heroic rewarded a creature before the targeting spell resolved";
const BESTOW: &str = "A bestow spell attached as an Aura and increased its host's stats";
const TRIBUTE: &str = "An opponent paid tribute and the creature entered with its counters";
const UNPAID: &str = "Declining tribute triggered the entrant's ability";
const TOKEN: &str = "Paying an inspired cost created enchantment creature tokens";
const HASTE: &str = "A creature with haste attacked on the turn it entered";
const DEVOTION: &str = "Aspect of Hydra increased power and toughness by green devotion";
const REMOVAL: &str = "A removal spell sent an opposing creature to the graveyard";

fn object(view: &Observation, id: CardId) -> Option<&ObjectView> {
    view.objects.iter().find(|o| o.id == id)
}
fn exact(view: &Observation, reference: ObjectRef) -> Option<&ObjectView> {
    object(view, reference.card).filter(|o| o.reference == reference)
}
fn own(view: &Observation) -> impl Iterator<Item = &ObjectView> + Clone {
    view.objects
        .iter()
        .filter(|o| o.zone == Zone::Battlefield && o.controller == view.viewer)
}
fn inspired(name: &str) -> bool {
    matches!(
        name,
        "Oreskos Sun Guide"
            | "Pain Seer"
            | "Deepwater Hypnotist"
            | "Servant of Tymaret"
            | "Kragma Butcher"
            | "Siren of the Silent Song"
    ) || makes_tokens(name)
}
fn makes_tokens(name: &str) -> bool {
    matches!(
        name,
        "God-Favored General" | "Aerie Worshippers" | "Satyr Nyx-Smith"
    )
}
fn heroic(name: &str) -> bool {
    matches!(
        name,
        "Hero of Iroas" | "Akroan Skyguard" | "Vanguard of Brimaz" | "Hero of Leina Tower"
    )
}
fn removal(name: &str) -> Option<i128> {
    match name {
        "Bile Blight" | "Bolt of Keranos" => Some(3),
        "Searing Blood" => Some(2),
        "Eye Gouge" => Some(1),
        _ => None,
    }
}
fn tribute(name: &str) -> Option<bool> {
    match name {
        "Snake of the Golden Grove" | "Pharagax Giant" | "Ornitharch" => Some(true),
        "Fanatic of Xenagos" | "Flame-Wreathed Phoenix" => Some(false),
        _ => None,
    }
}

#[derive(Default)]
struct Born {
    receipts: Vec<Value>,
    events: BTreeSet<&'static str>,
    mulligans: [u8; 2],
    untapped: BTreeSet<ObjectRef>,
}

impl Born {
    fn note(
        &mut self,
        coverage: &mut Coverage,
        event: &'static str,
        before: &Observation,
        details: Value,
    ) {
        if self.events.insert(event) {
            coverage.note(event);
            self.receipts
                .push(json!({"event":event,"turn":before.turn,"step":before.step,
                "viewer":before.viewer,"revision":before.revision,"details":details}));
        }
    }

    fn temple(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        let Action::ArrangeLibrary { card, destination } = *action else {
            return;
        };
        let Some((reference, definition)) = before
            .resolving
            .as_ref()
            .and_then(SpellView::source_identity)
        else {
            return;
        };
        if !matches!(
            definition.name(),
            "Temple of Enlightenment" | "Temple of Malice" | "Temple of Plenty"
        ) {
            return;
        }
        let Some(land) = exact(before, reference) else {
            return;
        };
        assert!(land.tapped && land.entered_this_turn);
        let choice = before.library_choice.as_ref().unwrap();
        assert!(!choice.surveil);
        assert_eq!(choice.remaining.len(), 1);
        assert_eq!(choice.remaining[0].id, card);
        assert!(matches!(
            destination,
            LibraryDestination::Top | LibraryDestination::Bottom
        ));
        let i = before.viewer.index();
        assert!(after.players[i].scried_or_surveilled_this_turn);
        assert_eq!(
            before.players[i].library_count,
            after.players[i].library_count
        );
        assert!(after.library_choice.is_none());
        if after.viewer == before.viewer && destination == LibraryDestination::Top {
            assert_eq!(
                after.known_library_top[i].unwrap().card,
                choice.remaining[0].card
            );
        }
        self.note(
            coverage,
            TEMPLE,
            before,
            json!({"temple":reference,"name":definition.name(),"destination":destination}),
        );
    }

    fn tribute(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        paid: bool,
    ) {
        let choice = before.entry_tribute.as_ref().unwrap();
        let entering = choice.entrant.expect("a cast creature is public");
        let creature = object(after, entering.card).unwrap();
        assert_eq!(creature.zone, Zone::Battlefield);
        assert_eq!(creature.controller, before.viewer.other());
        assert_ne!(creature.reference, entering);
        assert_eq!(creature.name, choice.card.name());
        assert_eq!(
            creature.counters.plus_one,
            if paid { u64::from(choice.counters) } else { 0 }
        );
        let trigger = after.stack.iter().find(|item| {
            matches!(item.kind, StackKind::TriggeredAbility { .. })
                && item
                    .source_identity()
                    .is_some_and(|(source, _)| source == creature.reference)
        });
        assert_eq!(trigger.is_some(), !paid);
        self.note(
            coverage,
            if paid { TRIBUTE } else { UNPAID },
            before,
            json!({
                "name":creature.name,"creature":creature.reference,"opponent":before.viewer,
                "counters":creature.counters.plus_one,"paid":paid,"trigger":trigger.map(|s|s.id)
            }),
        );
    }

    fn drum(&mut self, coverage: &mut Coverage, before: &Observation, after: &Observation) {
        if self.events.contains(DRUM) {
            return;
        }
        let mut tapped = own(before)
            .filter(|row| !row.tapped && exact(after, row.reference).is_some_and(|new| new.tapped));
        let Some(drum) = tapped.clone().find(|row| row.name == "Springleaf Drum") else {
            return;
        };
        let Some(creature) = tapped.find(|row| row.is_creature()) else {
            return;
        };
        let i = before.viewer.index();
        let old = before.players[i].mana;
        let new = after.players[i].mana;
        let mut production = [0; 6];
        for (index, amount) in production.iter_mut().enumerate() {
            *amount = new[index].checked_sub(old[index]).unwrap();
        }
        assert_eq!(production[..5].iter().sum::<u32>(), 1);
        assert_eq!(production[5], 0);
        self.note(
            coverage,
            DRUM,
            before,
            json!({"drum":drum.reference,"creature":creature.reference,
            "name":creature.name,"mana":production}),
        );
    }

    fn combat_and_untap(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        if *action == Action::FinishAttackers && !self.events.contains(HASTE) {
            for &id in &after.attackers {
                let attacker = object(after, id).unwrap();
                if attacker.entered_this_turn && attacker.keywords.contains(Keywords::HASTE) {
                    assert_eq!(attacker.controller, before.active);
                    assert!(attacker.attacking);
                    self.note(
                        coverage,
                        HASTE,
                        before,
                        json!({"attacker":attacker.reference,"name":attacker.name}),
                    );
                    break;
                }
            }
        }
        if self.events.contains(INSPIRED) {
            return;
        }
        if before.turn != after.turn {
            self.untapped.clear();
            for old in &before.objects {
                if old.zone == Zone::Battlefield
                    && old.controller == after.active
                    && old.tapped
                    && inspired(old.name)
                    && exact(after, old.reference).is_some_and(|row| !row.tapped)
                {
                    self.untapped.insert(old.reference);
                }
            }
        }
        for trigger in &after.stack {
            if matches!(trigger.kind, StackKind::TriggeredAbility { .. })
                && let Some((reference, card)) = trigger.source_identity()
                && self.untapped.contains(&reference)
                && inspired(card.name())
            {
                assert_eq!(trigger.controller, after.active);
                assert!(!trigger.source_tapped);
                self.note(
                    coverage,
                    INSPIRED,
                    before,
                    json!({"source":reference,"name":card.name(),
                    "turn":after.turn,"trigger":trigger.id}),
                );
                break;
            }
        }
    }
}

struct Resolution<'a> {
    packet: &'a SpellView,
    source: ObjectRef,
    name: &'static str,
    before: &'a Observation,
    after: &'a Observation,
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
        let (source, definition) = packet.source_identity()?;
        Some(Self {
            packet,
            source,
            name: definition.name(),
            before,
            after,
        })
    }

    fn new_tokens(&self) -> impl Iterator<Item = &ObjectView> + Clone {
        self.after.objects.iter().filter(|row| {
            row.zone == Zone::Battlefield
                && row.controller == self.packet.controller
                && row.is_token()
                && exact(self.before, row.reference).is_none()
        })
    }

    fn heroic(&self) -> Option<Value> {
        if !heroic(self.name) {
            return None;
        }
        let spell = self.after.stack.iter().find(|spell| {
            spell.kind == StackKind::Spell
                && !spell.is_copy
                && spell
                    .cast
                    .is_some_and(|cast| cast.caster == self.packet.controller)
                && spell
                    .targets
                    .iter()
                    .any(|target| target.object == Some(self.source))
                && self.before.stack.iter().any(|prior| prior.id == spell.id)
        })?;
        if self.name == "Vanguard of Brimaz" {
            let token = self.new_tokens().find(|t| t.has_subtype("Cat"))?;
            assert!(token.has_subtype("Soldier") && token.keywords.contains(Keywords::VIGILANCE));
            return Some(json!({"spell":spell.id,"cat_soldier":token.reference}));
        }
        let from = exact(self.before, self.source)?.counters.plus_one;
        let to = exact(self.after, self.source)?.counters.plus_one;
        if self.name == "Hero of Leina Tower" && to == from {
            return None;
        }
        assert!(to > from);
        if self.name != "Hero of Leina Tower" {
            assert_eq!(to, from + 1);
        }
        Some(json!({"spell":spell.id,"counters":[from,to]}))
    }

    fn tokens(&self, action: &Action) -> Option<Value> {
        let Action::PayResolutionMana { payment } = *action else {
            return None;
        };
        let (count, subtype, power, toughness, color, slot) = match self.name {
            "God-Favored General" => (2, "Soldier", 1, 1, colors::WHITE, 0),
            "Aerie Worshippers" => (1, "Bird", 2, 2, colors::BLUE, 1),
            "Satyr Nyx-Smith" => (1, "Elemental", 3, 1, colors::RED, 3),
            _ => return None,
        };
        assert_eq!(payment.iter().sum::<u32>(), 3);
        assert!(payment[slot] >= 1);
        let tokens: Vec<_> = self.new_tokens().collect();
        assert_eq!(tokens.len(), count);
        for token in &tokens {
            assert!(token.has_subtype(subtype));
            assert_eq!(token.kinds, CREATURE_KIND | ENCHANTMENT_KIND);
            assert_eq!(
                (token.power, token.toughness, token.colors),
                (power, toughness, color)
            );
            assert_eq!(token.keywords.contains(Keywords::FLYING), subtype == "Bird");
            assert_eq!(
                token.keywords.contains(Keywords::HASTE),
                subtype == "Elemental"
            );
        }
        Some(
            json!({"payment":payment,"subtype":subtype,"tokens":tokens.iter().map(|t|t.reference).collect::<Vec<_>>()}),
        )
    }

    fn bestow(&self) -> Option<Value> {
        let cast = self.packet.cast?;
        if cast.face != CastFace::Bestow {
            return None;
        }
        let parent = self.packet.source_identity()?.1.bestow_parent()?;
        let host = self.packet.targets.first()?.object?;
        let old = exact(self.before, host)?;
        let new = exact(self.after, host)?;
        let aura =
            object(self.after, self.source.card).filter(|row| row.zone == Zone::Battlefield)?;
        let (power, toughness) = match parent.name() {
            "Nyxborn Shieldmate" => (1, 2),
            "Nyxborn Eidolon" => (2, 1),
            "Spiteful Returned" => (1, 1),
            "Nyxborn Triton" => (2, 3),
            "Nyxborn Wolf" => (3, 1),
            "Nyxborn Rollicker"
            | "Noble Quarry"
            | "Ghostblade Eidolon"
            | "Flitterstep Eidolon"
            | "Everflame Eidolon" => (1, 1),
            "Eidolon of Countless Battles" => {
                let n = self
                    .after
                    .objects
                    .iter()
                    .filter(|o| {
                        o.zone == Zone::Battlefield
                            && o.controller == cast.caster
                            && (o.is_creature() || o.has_subtype("Aura"))
                    })
                    .count() as i128;
                (n, n)
            }
            _ => return None,
        };
        let price = parent.bestow()?.1;
        let discount = self
            .before
            .objects
            .iter()
            .filter(|row| {
                row.zone == Zone::Battlefield
                    && row.controller == cast.caster
                    && row.name == "Hero of Iroas"
            })
            .count() as u32;
        assert!(
            cast.payment
                .into_iter()
                .zip(price.colored)
                .all(|(paid, due)| paid >= due)
        );
        assert_eq!(
            cast.payment.iter().sum::<u32>(),
            price.colored.iter().sum::<u32>() + price.generic.saturating_sub(discount)
        );
        assert_ne!(self.source, aura.reference);
        assert_eq!(aura.attached_to, Some(host));
        assert!(aura.has_subtype("Aura"));
        assert_eq!(
            aura.kinds & (CREATURE_KIND | ENCHANTMENT_KIND),
            ENCHANTMENT_KIND
        );
        let extra =
            i128::from(old.name == "Eidolon of Countless Battles" && old.controller == cast.caster);
        assert_eq!(
            (new.power, new.toughness),
            (old.power + power + extra, old.toughness + toughness + extra)
        );
        Some(
            json!({"aura":aura.reference,"physical":parent.name(),"host":host,"bonus":[power,toughness],"payment":cast.payment}),
        )
    }

    fn spell(&self) -> Option<(&'static str, Value)> {
        if let Some(details) = self.bestow() {
            return Some((BESTOW, details));
        }
        let target = self.packet.targets.first()?.object?;
        let old = exact(self.before, target)?;
        if self.name == "Aspect of Hydra" {
            let devotion: i128 = self
                .before
                .objects
                .iter()
                .filter(|row| {
                    row.controller == self.packet.controller && row.zone == Zone::Battlefield
                })
                .map(|row| i128::from(row.card.cost().0[4]))
                .sum();
            if devotion == 0 {
                return None;
            }
            let new = exact(self.after, target)?;
            assert_eq!(
                (new.power, new.toughness),
                (old.power + devotion, old.toughness + devotion)
            );
            Some((
                DEVOTION,
                json!({"creature":target,"green":devotion,"from":[old.power,old.toughness],"to":[new.power,new.toughness]}),
            ))
        } else if removal(self.name).is_some() && old.controller != self.packet.controller {
            let grave = object(self.after, target.card)?;
            if grave.zone != Zone::Graveyard {
                return None;
            }
            assert_ne!(target, grave.reference);
            Some((
                REMOVAL,
                json!({"victim":target,"name":old.name,"toughness":old.toughness,"graveyard":grave.reference}),
            ))
        } else {
            None
        }
    }
}

impl Mechanics for Born {
    fn preferred_action(&self, view: &Observation, actions: &[Action]) -> Option<usize> {
        let missing = |event| !self.events.contains(event);
        let hand = || {
            view.objects
                .iter()
                .filter(|row| row.owner == view.viewer && row.zone == Zone::Hand)
        };
        // Three Temples supply all twelve land slots in each single-set deck.
        if let Some(index) = actions.iter().position(|a| *a == Action::Mulligan) {
            let used = self.mulligans[view.viewer.index()];
            let lands = hand().filter(|o| o.card.is_land()).count();
            return ((used < 2 && lands < 2) || (used < 4 && lands == 0)).then_some(index);
        }
        if actions.iter().any(|a| matches!(a, Action::Bottom { .. })) {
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
            let destination = if needs_land == card.card.is_land() {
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
        if let Some(choice) = &view.entry_tribute
            && let Some(pay) = tribute(choice.card.name())
        {
            return actions
                .iter()
                .position(|a| *a == Action::ChooseEntryTribute { pay });
        }
        if actions.iter().any(|a| matches!(a, Action::PlayLand { .. })) {
            return None;
        }
        let has_hero = own(view).any(|row| heroic(row.name));
        let has_body = own(view).any(|row| row.is_creature());
        let score = |action: &Action| -> Option<u64> {
            let id = match *action {
                Action::AnnouncePrintedManaAlternative {
                    face: CastFace::Bestow,
                    ..
                } if has_body && missing(BESTOW) => return Some(100),
                Action::PayResolutionMana { .. }
                    if view
                        .resolving
                        .as_ref()
                        .and_then(SpellView::source_identity)
                        .is_some_and(|(_, card)| makes_tokens(card.name())) =>
                {
                    return Some(100);
                }
                Action::AnnounceMana {
                    card, production, ..
                } if missing(DRUM)
                    && view.step == Step::Main1
                    && view.active == view.viewer
                    && view.stack.is_empty()
                    && view.announcing.is_none()
                    && object(view, card)?.name == "Springleaf Drum" =>
                {
                    let matching = hand()
                        .filter(|row| {
                            row.card
                                .cost()
                                .0
                                .into_iter()
                                .zip(production)
                                .any(|(n, m)| n > 0 && m > 0)
                        })
                        .count();
                    return Some(80 + matching as u64);
                }
                Action::ChooseAdditionalCost { object: reference }
                    if view
                        .announcing
                        .as_ref()
                        .and_then(SpellView::source_identity)
                        .is_some_and(|(_, card)| card.name() == "Springleaf Drum") =>
                {
                    let row = exact(view, reference)?;
                    return Some(if makes_tokens(row.name) {
                        99
                    } else if inspired(row.name) {
                        92
                    } else if row.summoning_sick {
                        70
                    } else {
                        50
                    });
                }
                Action::ChooseTarget {
                    target: Target::Card(id),
                } => {
                    let packet = view.announcing.as_ref()?;
                    let (_, source) = packet.source_identity()?;
                    let row = object(view, id)?;
                    if packet.kind != StackKind::Spell {
                        return None;
                    }
                    if let Some(amount) = removal(source.name()) {
                        return (row.controller != view.viewer)
                            .then_some(if row.toughness <= amount { 99 } else { 60 });
                    }
                    if row.controller == view.viewer
                        && (source.bestow_parent().is_some()
                            || matches!(
                                source.name(),
                                "Mortal's Ardor"
                                    | "Ephara's Radiance"
                                    | "Stratus Walk"
                                    | "Karametra's Favor"
                                    | "Mortal's Resolve"
                                    | "Retraction Helix"
                                    | "Evanescent Intellect"
                                    | "Aspect of Hydra"
                                    | "Reap What Is Sown"
                                    | "Rise to the Challenge"
                            ))
                    {
                        return Some(if heroic(row.name) && missing(HEROIC) {
                            99
                        } else {
                            75
                        });
                    }
                    return None;
                }
                Action::AnnounceCast { card }
                | Action::BeginCast { card, .. }
                | Action::Cast { card, .. } => card,
                _ => return None,
            };
            let row = object(view, id)?;
            let name = row.name;
            match name {
                "Springleaf Drum" if missing(DRUM) => Some(82),
                name if makes_tokens(name) && missing(TOKEN) => Some(89),
                name if tribute(name).is_some() => Some(94),
                "Impetuous Sunchaser" if missing(HASTE) => Some(79),
                "Aspect of Hydra" if missing(DEVOTION) && has_body => Some(95),
                name if removal(name).is_some()
                    && missing(REMOVAL)
                    && view.objects.iter().any(|o| {
                        o.zone == Zone::Battlefield
                            && o.controller != view.viewer
                            && o.is_creature()
                            && o.toughness <= removal(name).unwrap()
                    }) =>
                {
                    Some(89)
                }
                name if heroic(name) && !has_hero && missing(HEROIC) => Some(81),
                "Mortal's Ardor" | "Stratus Walk" | "Karametra's Favor" | "Ephara's Radiance"
                | "Reap What Is Sown"
                    if has_hero && missing(HEROIC) =>
                {
                    Some(91)
                }
                name if inspired(name) && missing(INSPIRED) => Some(77),
                _ if row.card.is_creature() => Some(60 + row.card.fixed_mana_value()),
                _ => None,
            }
        };
        actions
            .iter()
            .enumerate()
            .filter_map(|(i, a)| score(a).map(|value| (value, i)))
            .max()
            .map(|(_, i)| i)
    }

    fn record(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        match *action {
            Action::Mulligan => self.mulligans[before.viewer.index()] += 1,
            Action::ChooseEntryTribute { pay } => self.tribute(coverage, before, after, pay),
            Action::PayCosts { .. } => self.drum(coverage, before, after),
            Action::ArrangeLibrary { .. } => self.temple(coverage, before, after, action),
            _ => {}
        }
        self.combat_and_untap(coverage, before, after, action);
        let Some(result) = Resolution::completed(before, after, action) else {
            return;
        };
        let event = match result.packet.kind {
            StackKind::Spell => result.spell(),
            StackKind::TriggeredAbility { .. } => result
                .heroic()
                .map(|v| (HEROIC, v))
                .or_else(|| result.tokens(action).map(|v| (TOKEN, v))),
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
fn born_of_the_gods_complete_games_exercise_its_mechanics() {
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
        run_pair::<Born>("bng", &workload, &allowed, index, &mut coverage);
    }
    assert_eq!(decks.len(), 8);
    assert_eq!(coverage.games, 32);
    assert_eq!(coverage.cast_colors, colors::ALL);
    assert!(coverage.private_branches > 0);
    for event in [
        TEMPLE, DRUM, INSPIRED, HEROIC, BESTOW, TRIBUTE, UNPAID, TOKEN, HASTE, DEVOTION, REMOVAL,
    ] {
        assert!(
            coverage.events.contains_key(event),
            "missing {event}: {:?}",
            coverage.events
        );
    }
}

#[test]
fn every_born_of_the_gods_identity_is_supported() {
    let cards = members(SET, MEMBERS);
    assert_eq!(cards.values().collect::<BTreeSet<_>>().len(), MEMBERS);
    for (name, oracle) in cards {
        let card = Card::from_name(&name).unwrap_or_else(|| panic!("missing {name}"));
        assert!(card.is_supported(), "gated {name}");
        assert_eq!(card.info().oracle_id, Some(oracle.as_str()), "{name}");
    }
}
