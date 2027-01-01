//! Journey into Nyx constructed games with deterministic public event receipts.
use rustmage::*;
use rustmage_core::cards::{CREATURE_KIND, ENCHANTMENT_KIND, colors};
use serde_json::{Value, json};
use std::collections::BTreeSet;

#[path = "support/complete_games.rs"]
mod complete_games;
use complete_games::*;

const SET: &str = include_str!("../data/sets/jou.json");
const DECKS: &str = include_str!("../data/decks/jou-set.json");
const MEMBERS: usize = 165;

const STRIVE: &str = "Strive paid for multiple distinct creature targets";
const HEROIC: &str = "Heroic rewarded a friendly creature before the spell targeting it resolved";
const BESTOW: &str = "A bestowed Aura attached to its target and increased its stats";
const CONSTELLATION: &str = "Constellation rewarded a friendly enchantment entering";
const INSPIRED: &str = "Untapping an inspired creature triggered its ability";
const SCRY: &str = "A tapped Temple let its controller scry one";
const MANA: &str = "Mana Confluence tapped and paid one life for colored mana";
const SPIDER: &str = "Sacrificing Renowned Weaver made a Spider enchantment creature";
const COPY: &str = "Twinflame copied a creature and gave the token haste";
const HIND: &str = "Golden Hind untapped and provided green mana";
const GROWTH: &str = "A Strive spell increased multiple creatures' power";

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
        "Satyr Hoplite"
            | "Lagonna-Band Trailblazer"
            | "Sage of Hours"
            | "War-Wing Siren"
            | "Bloodcrazed Hoplite"
            | "Battlefield Thaumaturge"
            | "Akroan Line Breaker"
    )
}

fn inspired(name: &str) -> bool {
    matches!(name, "Disciple of Deceit" | "Daring Thief")
}

fn strive_price(name: &str) -> Option<ManaCost> {
    use ChoiceColor::*;
    Some(match name {
        "Launch the Fleet" => ManaCost::with_symbols(1, &[]),
        "Aerial Formation" => ManaCost::with_symbols(2, &[Blue]),
        "Ajani's Presence" => ManaCost::with_symbols(2, &[White]),
        "Cruel Feeding" => ManaCost::with_symbols(2, &[Black]),
        "Blinding Flare" => ManaCost::with_symbols(0, &[Red]),
        "Hour of Need" => ManaCost::with_symbols(1, &[Blue]),
        "Rouse the Mob" | "Twinflame" => ManaCost::with_symbols(2, &[Red]),
        "Nature's Panoply" => ManaCost::with_symbols(2, &[Green]),
        "Setessan Tactics" => ManaCost::with_symbols(0, &[Green]),
        "Solidarity of Heroes" => ManaCost::with_symbols(1, &[Green]),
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
            "Gnarled Scarhide" => (2, 1),
            "Mogis's Warhound" => (2, 2),
            "Crystalline Nautilus" => (4, 4),
            "Spirespine" => (4, 1),
            "Hypnotic Siren" => (1, 1),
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
        let spell = self.after.stack.iter().find(|item| {
            item.kind == StackKind::Spell
                && !item.is_copy
                && item
                    .cast
                    .is_some_and(|cast| cast.caster == self.packet.controller)
                && item
                    .targets
                    .iter()
                    .any(|target| target.object == Some(self.source))
                && self.before.stack.iter().any(|old| old.id == item.id)
        })?;
        let benefit = match self.name {
            "Battlefield Thaumaturge" => {
                if old.keywords.contains(Keywords::HEXPROOF) {
                    return None;
                }
                assert!(new.keywords.contains(Keywords::HEXPROOF));
                json!({"hexproof":true})
            }
            "Akroan Line Breaker" => {
                assert_eq!(new.power, old.power + 2);
                json!({"power":[old.power,new.power]})
            }
            _ => {
                assert_eq!(new.counters.plus_one, old.counters.plus_one + 1);
                json!({"counters":[old.counters.plus_one,new.counters.plus_one]})
            }
        };
        Some(json!({"spell":spell.id,"benefit":benefit}))
    }

    fn constellation(&self) -> Option<Value> {
        let p = self.packet.controller.index();
        let q = self.packet.controller.other().index();
        let change = match self.name {
            "Eidolon of Blossoms" => {
                assert_eq!(
                    self.after.players[p].cards_drawn_this_turn,
                    self.before.players[p].cards_drawn_this_turn + 1
                );
                json!({"draw":1})
            }
            "Grim Guardian" => {
                assert_eq!(self.after.players[q].life, self.before.players[q].life - 1);
                json!({"opponent_life":[self.before.players[q].life,self.after.players[q].life]})
            }
            "Underworld Coinsmith" => {
                assert_eq!(self.after.players[p].life, self.before.players[p].life + 1);
                json!({"life":[self.before.players[p].life,self.after.players[p].life]})
            }
            "Oakheart Dryads" => {
                let target = self.packet.targets.first()?.object?;
                let old = exact(self.before, target)?;
                let new = exact(self.after, target)?;
                assert_eq!(
                    (new.power, new.toughness),
                    (old.power + 1, old.toughness + 1)
                );
                json!({"creature":target,"bonus":[1,1]})
            }
            _ => return None,
        };
        let entrant = self.packet.entering_object?;
        let enchantment = exact(self.before, entrant)?;
        if enchantment.controller != self.packet.controller
            || enchantment.kinds & ENCHANTMENT_KIND == 0
        {
            return None;
        }
        Some(json!({"enchantment":entrant,"name":enchantment.name,"result":change}))
    }

    fn growth(&self) -> Option<Value> {
        let bonus = match self.name {
            "Aerial Formation" | "Ajani's Presence" | "Nature's Panoply" | "Setessan Tactics"
            | "Cruel Feeding" => 1,
            "Rouse the Mob" => 2,
            _ => return None,
        };
        let mut recipients = Vec::new();
        for target in &self.packet.targets {
            let reference = target.object?;
            let old = exact(self.before, reference)?;
            let new = exact(self.after, reference)?;
            assert_eq!(new.power, old.power + bonus);
            recipients.push(reference);
        }
        (recipients.len() >= 2).then(|| json!({"beneficiaries":recipients,"power_bonus":bonus}))
    }

    fn new_tokens(&self) -> impl Iterator<Item = &ObjectView> {
        self.after.objects.iter().filter(|row| {
            row.controller == self.packet.controller
                && row.zone == Zone::Battlefield
                && row.is_token()
                && exact(self.before, row.reference).is_none()
        })
    }

    fn spider(&self) -> Option<Value> {
        if self.name != "Renowned Weaver" {
            return None;
        }
        let sacrificed = object(self.before, self.source.card)?;
        if sacrificed.zone != Zone::Graveyard {
            return None;
        }
        assert_ne!(sacrificed.reference, self.source);
        let spider = self.new_tokens().find(|row| row.has_subtype("Spider"))?;
        assert_eq!(
            spider.kinds & (CREATURE_KIND | ENCHANTMENT_KIND),
            CREATURE_KIND | ENCHANTMENT_KIND
        );
        assert!(spider.keywords.contains(Keywords::REACH));
        assert_eq!((spider.power, spider.toughness), (1, 3));
        assert_eq!(spider.colors, colors::GREEN);
        Some(json!({"sacrifice":sacrificed.reference,"spider":spider.reference}))
    }

    fn copy(&self) -> Option<Value> {
        if self.name != "Twinflame" {
            return None;
        }
        for target in &self.packet.targets {
            let Some(old) = target
                .object
                .and_then(|reference| exact(self.before, reference))
            else {
                continue;
            };
            if let Some(copy) = self.new_tokens().find(|row| row.name == old.name) {
                assert!(copy.keywords.contains(Keywords::HASTE));
                return Some(
                    json!({"copied":old.reference,"token":copy.reference,"name":copy.name}),
                );
            }
        }
        None
    }
}

#[derive(Default)]
struct Journey {
    seen: BTreeSet<&'static str>,
    receipts: Vec<Value>,
    mulligans: [u8; 2],
    untapped: BTreeSet<ObjectRef>,
}

impl Journey {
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

    fn mana(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        let (card, production) = match *action {
            Action::ActivateMana {
                card, production, ..
            } => (card, production),
            Action::TapMana { card }
                if object(before, card).is_some_and(|row| row.name == "Golden Hind") =>
            {
                (card, [0, 0, 0, 0, 1, 0])
            }
            _ => return,
        };
        let old = object(before, card).unwrap();
        let p = old.controller.index();
        let event = match old.name {
            "Mana Confluence" => MANA,
            "Golden Hind" if self.untapped.contains(&old.reference) => HIND,
            _ => return,
        };
        if self.seen.contains(event)
            || before.objects.iter().any(|row| {
                row.zone == Zone::Battlefield
                    && (row.name == "Dictate of Karametra"
                        || row.attached_to == Some(old.reference) && row.name == "Market Festival")
            })
        {
            return;
        }
        let new = exact(after, old.reference).unwrap();
        assert!(!old.tapped && new.tapped);
        assert_eq!(production[..5].iter().sum::<u32>(), 1);
        assert_eq!(production[5], 0);
        let mut expected = before.players[p].mana;
        for (slot, amount) in expected.iter_mut().zip(production) {
            *slot += amount;
        }
        assert_eq!(after.players[p].mana, expected);
        if event == MANA {
            assert_eq!(after.players[p].life, before.players[p].life - 1);
        } else {
            assert_eq!(production[4], 1);
        }
        self.note(
            coverage,
            event,
            before,
            json!({"permanent":old.reference,"mana":production,
            "life":[before.players[p].life,after.players[p].life]}),
        );
    }

    fn untap(&mut self, coverage: &mut Coverage, before: &Observation, after: &Observation) {
        if before.turn != after.turn {
            for old in &before.objects {
                if old.zone == Zone::Battlefield
                    && old.controller == after.active
                    && old.tapped
                    && (inspired(old.name) || old.name == "Golden Hind")
                    && exact(after, old.reference).is_some_and(|new| !new.tapped)
                {
                    self.untapped.insert(old.reference);
                }
            }
        }
        if self.seen.contains(INSPIRED) {
            return;
        }
        for packet in &after.stack {
            if !matches!(packet.kind, StackKind::TriggeredAbility { .. }) {
                continue;
            }
            if let Some((source, card)) = packet.source_identity()
                && inspired(card.name())
                && self.untapped.contains(&source)
            {
                assert!(!packet.source_tapped);
                assert_eq!(packet.controller, after.active);
                self.note(
                    coverage,
                    INSPIRED,
                    before,
                    json!({"source":source,"name":card.name(),"trigger":packet.id,
                    "targets":packet.targets,"began_turn":after.turn}),
                );
            }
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
        if !matches!(source.name(), "Temple of Malady" | "Temple of Epiphany") {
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

    fn strive(&mut self, coverage: &mut Coverage, before: &Observation, after: &Observation) {
        if self.seen.contains(STRIVE) {
            return;
        }
        for spell in &after.stack {
            if spell.kind != StackKind::Spell
                || spell.is_copy
                || spell.targets.len() < 2
                || before.stack.iter().any(|old| old.id == spell.id)
            {
                continue;
            }
            let (_, card) = spell.source_identity().unwrap();
            let Some(extra) = strive_price(card.name()) else {
                continue;
            };
            let cast = spell.cast.unwrap();
            let mut targets = BTreeSet::new();
            for target in &spell.targets {
                let reference = target.object.unwrap();
                assert!(targets.insert(reference));
                assert!(exact(before, reference).unwrap().is_creature());
            }
            let reducers = before
                .objects
                .iter()
                .filter(|row| {
                    row.zone == Zone::Battlefield
                        && row.controller == cast.caster
                        && row.name == "Battlefield Thaumaturge"
                })
                .count();
            let (mut colored, generic) = card.cost();
            let extra_count = (targets.len() - 1) as u32;
            for (symbol, increment) in colored.iter_mut().zip(extra.colored) {
                *symbol += increment * extra_count;
            }
            let price = ManaCost {
                colored,
                generic: (generic + extra.generic * extra_count)
                    .saturating_sub((reducers * targets.len()) as u32),
            };
            paid(cast.payment, price);
            assert_eq!(spell.mana_value(), card.fixed_mana_value());
            if cast.payment.iter().sum::<u32>() as u64 > spell.mana_value() {
                self.note(coverage,STRIVE,before,json!({
                    "spell": spell.id, "name": card.name(), "targets": targets,
                    "reduction_sources": reducers, "paid": cast.payment, "mana_value": spell.mana_value(),
                }));
            }
        }
    }
}

impl Mechanics for Journey {
    fn preferred_action(&self, view: &Observation, actions: &[Action]) -> Option<usize> {
        let missing = |event| !self.seen.contains(event);
        let hand = || {
            view.objects
                .iter()
                .filter(|row| row.zone == Zone::Hand && row.owner == view.viewer)
        };
        // JOU has only three nonbasic lands, so each deck contains twelve mana lands.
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
        let score = |action: &Action| -> Option<u64> {
            let id = match *action {
                Action::AnnouncePrintedManaAlternative {
                    face: CastFace::Bestow,
                    ..
                } if missing(BESTOW) => return Some(100),
                Action::TapMana { card } | Action::ActivateMana { card, .. }
                    if view.active == view.viewer
                        && view.step == Step::Main1
                        && view.stack.is_empty()
                        && view.announcing.is_none() =>
                {
                    let row = object(view, card)?;
                    if row.name == "Golden Hind"
                        && self.untapped.contains(&row.reference)
                        && missing(HIND)
                    {
                        return Some(95);
                    }
                    if row.name == "Mana Confluence"
                        && missing(MANA)
                        && view.players[view.viewer.index()].life > 1
                        && let Action::ActivateMana { production, .. } = *action
                    {
                        let matches = hand()
                            .filter(|card| {
                                card.card
                                    .cost()
                                    .0
                                    .into_iter()
                                    .zip(production)
                                    .any(|(n, m)| n > 0 && m > 0)
                            })
                            .count();
                        return Some(80 + matches as u64);
                    }
                    return None;
                }
                Action::ChooseTarget {
                    target: Target::Card(card),
                } => {
                    let packet = view.announcing.as_ref()?;
                    let (_, card_type) = packet.source_identity()?;
                    let row = object(view, card)?;
                    if packet.kind == StackKind::Spell
                        && (strive_price(card_type.name()).is_some()
                            || card_type.bestow_parent().is_some())
                    {
                        if row.controller == view.viewer {
                            return Some(if heroic(row.name) && missing(HEROIC) {
                                98
                            } else {
                                70
                            });
                        }
                        if missing(STRIVE) {
                            return Some(50);
                        }
                    }
                    return None;
                }
                Action::AnnounceActivate { card, .. }
                | Action::BeginActivate { card, .. }
                | Action::Activate { card, .. }
                    if missing(SPIDER) && object(view, card)?.name == "Renowned Weaver" =>
                {
                    return Some(68);
                }
                Action::AnnounceCast { card }
                | Action::BeginCast { card, .. }
                | Action::Cast { card, .. } => card,
                _ => return None,
            };
            let row = object(view, id)?;
            match row.name {
                name if inspired(name) && missing(INSPIRED) => Some(78),
                "Golden Hind" if missing(HIND) => Some(77),
                name if heroic(name) && missing(HEROIC) && !has_hero => Some(76),
                "Grim Guardian"
                | "Underworld Coinsmith"
                | "Oakheart Dryads"
                | "Eidolon of Blossoms"
                    if missing(CONSTELLATION) =>
                {
                    Some(75)
                }
                "Twinflame" if missing(COPY) && own_count > 0 => Some(74),
                name if strive_price(name).is_some()
                    && (own_count >= 2 && missing(STRIVE) || has_hero && missing(HEROIC)) =>
                {
                    Some(73)
                }
                "Renowned Weaver" if missing(SPIDER) => Some(69),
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
        self.untap(coverage, before, after);
        self.mana(coverage, before, after, action);
        self.scry(coverage, before, after, action);
        self.strive(coverage, before, after);
        let Some(result) = Resolution::completed(before, after, action) else {
            return;
        };
        let event = match result.packet.kind {
            StackKind::Spell => result
                .bestow()
                .map(|v| (BESTOW, v))
                .or_else(|| result.growth().map(|v| (GROWTH, v)))
                .or_else(|| result.copy().map(|v| (COPY, v))),
            StackKind::TriggeredAbility { .. } => result
                .heroic()
                .map(|v| (HEROIC, v))
                .or_else(|| result.constellation().map(|v| (CONSTELLATION, v))),
            StackKind::ActivatedAbility { .. } => result.spider().map(|v| (SPIDER, v)),
            _ => None,
        };
        if let Some((event, details)) = event {
            self.note(coverage,event,before,json!({
                "packet": result.packet.id, "source": result.source, "name": result.name, "result": details,
            }));
        }
    }

    fn receipts(&self) -> Option<&[Value]> {
        Some(&self.receipts)
    }
}

#[test]
fn journey_into_nyx_complete_games_exercise_its_mechanics() {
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
        run_pair::<Journey>("jou", &workload, &allowed, index, &mut coverage);
    }
    assert_eq!(decks.len(), 8);
    assert_eq!(coverage.games, 32);
    assert_eq!(coverage.cast_colors, colors::ALL);
    assert!(coverage.private_branches > 0);
    for event in [
        STRIVE,
        HEROIC,
        BESTOW,
        CONSTELLATION,
        SCRY,
        MANA,
        INSPIRED,
        HIND,
        SPIDER,
        COPY,
        GROWTH,
    ] {
        assert!(
            coverage.events.contains_key(event),
            "missing {event}: {:?}",
            coverage.events
        );
    }
}

#[test]
fn every_journey_into_nyx_identity_is_supported() {
    let cards = members(SET, MEMBERS);
    assert_eq!(cards.values().collect::<BTreeSet<_>>().len(), MEMBERS);
    for (name, oracle) in cards {
        let card = Card::from_name(&name).unwrap_or_else(|| panic!("missing {name}"));
        assert!(card.is_supported(), "gated {name}");
        assert_eq!(card.info().oracle_id, Some(oracle.as_str()), "{name}");
    }
}
