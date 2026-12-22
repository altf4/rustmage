//! Constructed ELD games, with evidence taken from observed state changes.
use rustmage::*;
use serde_json::{Value, json};
use std::{collections::BTreeSet, ops::Range};

#[path = "support/complete_games.rs"]
mod complete_games;
use complete_games::*;

const SET: &str = include_str!("../data/sets/eld.json");
const DECKS: &str = include_str!("../data/decks/eld-set-only.json");

const ADVENTURE: &str = "An Adventure was cast using its inset cost";
const COPIED: &str = "Lucky Clover copied an Adventure on the stack";
const EXILED: &str = "A resolved Adventure gave its caster permission to play the permanent";
const REPLAYED: &str = "An adventurer returned from exile as a paid creature spell";
const INNKEEPER: &str = "An adventurer triggered Edgewall Innkeeper and drew a card";
const WISH: &str = "Granted selected a noncreature from the sideboard";
const ADAMANT: &str = "Three mana of the right color produced an entry counter";
const FOOD: &str = "A Food token entered the battlefield";
const EAT: &str = "A Food activation resolved for three life";
const OVEN: &str = "Witch's Oven created Food after sacrificing a creature";
const CAT: &str = "Cauldron Familiar returned from the graveyard";
const WOLVES: &str = "Garruk created two Wolves";
const WALKER: &str = "A planeswalker loyalty ability resolved";
const GEAR: &str = "Equipment became attached to a Knight";
const KNIGHT: &str = "Casting a Knight created a Human";
const CASTLE: &str = "A Castle's nonmana ability resolved";
const PLAY_LAND: &str = "A land was played";
const LAND: &str = "An untapped common land triggered its bonus";
const HYBRID: &str = "A hybrid spell used both of its printed colors";
const AURA: &str = "An Aura became attached";
const URGE: &str = "Covetous Urge gave its caster permission to cast the chosen nonland";
const X: &str = "Stonecoil Serpent entered with exactly X counters";
const FREE: &str = "Fires of Invention let its controller cast a spell for free";
const SECOND: &str = "Drawing a second card triggered Improbable Alliance";

fn exact(view: &Observation, object: ObjectRef) -> Option<&ObjectView> {
    view.objects.iter().find(|o| o.reference == object)
}
fn field(view: &Observation) -> impl Iterator<Item = &ObjectView> {
    view.objects
        .iter()
        .filter(|o| o.zone == Zone::Battlefield && !o.phased_out)
}
fn finished<'a>(before: &'a Observation, after: &Observation) -> Option<&'a SpellView> {
    before
        .resolving
        .as_ref()
        .or_else(|| before.stack.last())
        .filter(|packet| {
            after
                .stack
                .iter()
                .chain(after.resolving.as_ref())
                .all(|o| o.id != packet.id)
        })
}
#[derive(Default)]
struct Eldraine {
    receipts: Vec<Value>,
    // Set when a legal announcement uses an exact Adventure permission.
    // A different permission on a later exile does not earn the replay event.
    playing: Option<(CardId, Card, Player)>,
}

impl Eldraine {
    fn note(&mut self, c: &mut Coverage, event: &'static str, facts: Value) {
        c.note(event);
        self.receipts.push(json!({"event":event, "evidence":facts}));
    }

    fn stack(&mut self, c: &mut Coverage, before: &Observation, after: &Observation) {
        for spell in &after.stack {
            if before.stack.iter().any(|o| o.id == spell.id) {
                continue;
            }
            let Some((source, card)) = spell.source_identity() else {
                continue;
            };
            if matches!(spell.kind, StackKind::TriggeredAbility { .. })
                && matches!(
                    card.name(),
                    "Dwarven Mine"
                        | "Witch's Cottage"
                        | "Idyllic Grange"
                        | "Gingerbread Cabin"
                        | "Mystic Sanctuary"
                )
                && exact(after, source).is_some_and(|o| !o.tapped && o.zone == Zone::Battlefield)
            {
                self.note(
                    c,
                    LAND,
                    json!({"land":card.name(),"source":source,"turn":after.turn}),
                );
            }
            if spell.kind != StackKind::Spell {
                continue;
            }
            if spell.is_copy {
                if card.adventure_parent().is_some()
                    && let Some(original) = after.stack.iter().find(|s| {
                        !s.is_copy
                            && s.kind == StackKind::Spell
                            && s.source_identity().is_some_and(|(_, other)| other == card)
                    })
                {
                    self.note(c,COPIED,json!({"spell":card.name(),"original":original.id,"copy":spell.id,"turn":after.turn}));
                }
                continue;
            }
            let Some(cast) = spell.cast else { continue };
            let details = || {
                json!({"spell":card.name(),"source":source,"turn":after.turn,
                "caster":cast.caster,"origin":cast.origin,"face":cast.face,"payment":cast.payment})
            };
            if cast.face == CastFace::Adventure && cast.method == CastMethod::Normal {
                assert_eq!(card.adventure_parent(), cast.physical_card);
                assert!(card.adventure_parent().is_some());
                assert_eq!(
                    cast.payment.iter().sum::<u32>() as u64,
                    card.fixed_mana_value()
                );
                self.note(c, ADVENTURE, details());
            }
            if cast.origin == Zone::Exile
                && cast.face == CastFace::Normal
                && card.adventure_spell().is_some()
                && cast.method == CastMethod::Normal
                && self.playing == Some((source.card, card, cast.caster))
            {
                self.playing = None;
                assert!(cast.payment.iter().any(|&m| m > 0));
                self.note(c, REPLAYED, details());
            }
            if card.info().mana_cost.contains('/')
                && cast.payment[..5].iter().filter(|&&n| n > 0).count() == 2
            {
                self.note(c, HYBRID, details());
            }
            if cast.method == CastMethod::Free
                && card.name() != "Once Upon a Time"
                && field(after)
                    .any(|o| o.controller == cast.caster && o.name() == "Fires of Invention")
            {
                assert_eq!(cast.payment, [0; 6]);
                assert_eq!(after.active, cast.caster);
                assert!(
                    spell.mana_value()
                        <= field(after)
                            .filter(|o| o.controller == cast.caster && o.card.is_land())
                            .count() as u64
                );
                self.note(c, FREE, details());
            }
        }
        for right in after
            .adventures
            .iter()
            .filter(|r| !before.adventures.contains(r))
        {
            let object = exact(after, right.object).unwrap();
            assert_eq!((object.zone, object.card), (Zone::Exile, right.card));
            self.note(
                c,
                EXILED,
                json!({"card":object.name(),"id":object.id,
                "exiled":right.object,"caster":right.player,"turn":after.turn}),
            );
        }
    }

    fn permanents(&mut self, c: &mut Coverage, before: &Observation, after: &Observation) {
        for o in field(after) {
            let prior = exact(before, o.reference).filter(|old| old.zone == Zone::Battlefield);
            if let Some(host) = o.attached_to
                && prior.is_none_or(|old| old.attached_to != Some(host))
                && let Some(bearer) = exact(after, host)
            {
                let event = if o.has_subtype("Aura") {
                    AURA
                } else if o.has_subtype("Equipment") && bearer.has_subtype("Knight") {
                    GEAR
                } else {
                    continue;
                };
                self.note(
                    c,
                    event,
                    json!({"card":o.card.name(),"bearer":bearer.card.name(),
                    "attached":o.reference,"host":host,"turn":after.turn}),
                );
            }
            if prior.is_some() {
                continue;
            }
            if o.is_token() && o.has_subtype("Food") {
                self.note(
                    c,
                    FOOD,
                    json!({"token":o.reference,"turn":after.turn,"player":o.controller}),
                );
            }
            if o.name() == "Cauldron Familiar"
                && let Some(old) = before
                    .objects
                    .iter()
                    .find(|a| a.id == o.id && a.zone == Zone::Graveyard)
            {
                assert_ne!(old.reference, o.reference);
                self.note(
                    c,
                    CAT,
                    json!({"old":old.reference,"returned":o.reference,"turn":after.turn}),
                );
            }
        }
    }

    fn resolution(&mut self, c: &mut Coverage, before: &Observation, after: &Observation) {
        let Some(s) = finished(before, after) else {
            return;
        };
        let Some((source, card)) = s.source_identity() else {
            return;
        };
        let p = s.controller;
        let name = card.name();
        let facts = || json!({"card":name,"source":source,"player":p,"turn":after.turn});
        let tokens = |kind: &str| {
            field(after)
                .filter(|o| {
                    o.controller == p
                        && o.is_token()
                        && o.has_subtype(kind)
                        && exact(before, o.reference).is_none()
                })
                .count()
        };
        match s.kind {
            StackKind::Spell => {
                let Some(o) = field(after).find(|o| o.id == source.card) else {
                    return;
                };
                if name == "Stonecoil Serpent" {
                    let x = s.x.unwrap();
                    assert_eq!(o.counters.plus_one, u64::from(x));
                    self.note(
                        c,
                        X,
                        json!({"spell":source,"entered":o.reference,"x":x,"turn":after.turn}),
                    );
                }
                let Some(cast) = s.cast else { return };
                let paid = cast.payment;
                let applies = match name {
                    "Ardenvale Paladin" => paid[0] >= 3,
                    "Vantress Paladin" => paid[1] >= 3,
                    "Locthwain Paladin" => paid[2] >= 3,
                    "Embereth Paladin" => paid[3] >= 3,
                    "Henge Walker" => paid[..5].iter().any(|&m| m >= 3),
                    _ => return,
                };
                assert_eq!(o.counters.plus_one, u64::from(applies));
                if applies {
                    self.note(
                        c,
                        ADAMANT,
                        json!({"card":name,"entered":o.reference,"payment":paid,
                        "turn":after.turn,"counters":o.counters.plus_one}),
                    );
                }
            }
            StackKind::ActivatedAbility { .. } => {
                if card.is_planeswalker() {
                    self.note(c, WALKER, facts());
                    if name == "Garruk, Cursed Huntsman" && tokens("Wolf") == 2 {
                        self.note(c, WOLVES, facts());
                    }
                } else if name.starts_with("Castle ") {
                    self.note(c, CASTLE, facts());
                } else if name == "Witch's Oven" && tokens("Food") > 0 {
                    self.note(c, OVEN, facts());
                } else if card.has_subtype("Food")
                    && after.players[p.index()].life == before.players[p.index()].life + 3
                {
                    self.note(c, EAT, facts());
                }
            }
            StackKind::TriggeredAbility { .. } => match name {
                "Edgewall Innkeeper"
                    if after.players[p.index()].hand_count
                        == before.players[p.index()].hand_count + 1 =>
                {
                    self.note(c, INNKEEPER, facts())
                }
                "Worthy Knight" if tokens("Human") == 1 => self.note(c, KNIGHT, facts()),
                "Improbable Alliance" if tokens("Faerie") == 1 => self.note(c, SECOND, facts()),
                _ => {}
            },
            _ => {}
        }
    }
}

impl Mechanics for Eldraine {
    fn preferred_action(&self, before: &Observation, actions: &[Action]) -> Option<usize> {
        // Pair the Oven's activation preference below with its actual cost
        // choice. The first eligible creature can be an unrelated token.
        if before.announcing.as_ref().is_some_and(|s| {
            s.source_identity().is_some_and(|(_, card)| card.name() == "Witch's Oven")
        }) && let Some(cat) = field(before).find(|o| {
            o.controller == before.viewer && o.name() == "Cauldron Familiar"
        }) && let Some(index) = actions.iter().position(|a| {
            matches!(a, Action::ChooseAdditionalCost { object } if *object == cat.reference)
        }) {
            return Some(index);
        }
        // Exercise a split hybrid price whenever one is affordable.
        if let Some(i) = actions.iter().position(|a| {
            let Action::ChooseSpellCost { cost } = a else {
                return false;
            };
            before.cost_choices.iter().any(|row| {
                row.index == *cost && row.cost.colored[..5].iter().filter(|&&n| n != 0).count() == 2
            })
        }) {
            return Some(i);
        }
        // Leave one mana for follow-ups when a substantial Hydra is
        // still available, keeping a meaningful choice of which lands to use.
        if before.announcing.as_ref().is_some_and(|s| {
            s.source_identity()
                .is_some_and(|(_, c)| c.name() == "Steelbane Hydra")
        }) && let Some(maximum) = actions
            .iter()
            .filter_map(|a| match a {
                Action::ChooseX { value } => Some(*value),
                _ => None,
            })
            .max()
            && maximum >= 3
            && let Some(i) = actions
                .iter()
                .position(|a| matches!(a, Action::ChooseX { value } if *value == maximum - 1))
        {
            return Some(i);
        }
        let pass = actions.iter().position(|a| matches!(a, Action::Pass))?;
        if before
            .stack
            .last()
            .is_some_and(|s| s.controller == before.viewer)
        {
            return Some(pass);
        }
        if before.active == before.viewer && matches!(before.step, Step::Upkeep | Step::Draw) {
            return Some(pass);
        }
        let object = |id: CardId| before.objects.iter().find(|o| o.id == id);
        // A free first spell has to precede all ordinary spells. Resolve it while available.
        if let Some(i) = actions.iter().position(|a| {
            matches!(a,Action::AnnounceFree{card,..} if
                object(*card).is_some_and(|o|o.name()=="Once Upon a Time"))
        }) {
            return Some(i);
        }
        if actions.iter().any(|a| matches!(a, Action::PlayLand { .. })) {
            return None;
        }
        // When both halves can be cast, take the trip first. Prefer an existing
        // exile permission to spending more cards out of hand.
        if let Some(i) = actions.iter().position(|a| {
            matches!(a,Action::AnnounceExile{card,..} if
            before.adventures.iter().any(|r|r.object.card==*card && r.player==before.viewer))
        }) {
            return Some(i);
        }
        let announce = |a: &Action| match a {
            Action::AnnounceCast { card }
            | Action::Cast { card, .. }
            | Action::BeginCast { card, .. } => object(*card),
            _ => None,
        };
        if let Some(i) = actions.iter().position(|a| {
            announce(a).is_some_and(|o| {
                matches!(
                    o.name(),
                    "Lucky Clover"
                        | "Edgewall Innkeeper"
                        | "Fires of Invention"
                        | "Improbable Alliance"
                )
            })
        }) {
            return Some(i);
        }
        if let Some(i) = actions.iter().position(|a| {
            matches!(
                a,
                Action::AnnounceFree { .. } | Action::AnnounceAdventure { .. }
            )
        }) {
            return Some(i);
        }
        if before.active != before.viewer || !before.stack.is_empty() {
            return None;
        }
        if let Some((i, _)) = actions
            .iter()
            .enumerate()
            .filter_map(|(i, a)| {
                let card = announce(a)?.card;
                let value = if card.name() == "Stonecoil Serpent" {
                    2
                } else {
                    card.fixed_mana_value()
                };
                Some((i, (value, matches!(a, Action::AnnounceCast { .. }))))
            })
            .max_by_key(|&(_, score)| score)
        {
            return Some(i);
        }
        if !matches!(before.step, Step::Main1 | Step::Main2) {
            return None;
        }
        // Syr Gwyn grants equip Knight for {0}. Re-equipping the
        // same bearer is legal and could otherwise repeat forever.
        let mut equipped = false;
        for (i, action) in actions.iter().enumerate() {
            if let Action::AnnounceSubtypeGrant { source, .. } = action
                && let Some(o) = exact(before, *source)
                && o.has_subtype("Equipment")
            {
                if o.attached_to.is_none() {
                    return Some(i);
                }
                equipped = true;
            }
        }
        // A Familiar can eat the Food from the Oven on its way back.
        actions
            .iter()
            .enumerate()
            .filter_map(|(i, a)| {
                let Action::AnnounceActivate { card, ability, .. } = a else {
                    return None;
                };
                let o = object(*card)?;
                let rank = match o.name() {
                    "Cauldron Familiar" if o.zone == Zone::Graveyard => 7,
                    "Witch's Oven"
                        if field(before).any(|o| {
                            o.controller == before.viewer && o.name() == "Cauldron Familiar"
                        }) =>
                    {
                        6
                    }
                    "Garruk, Cursed Huntsman" if *ability == 0 => 5,
                    _ if o.card.is_planeswalker() => 4,
                    _ if o.has_subtype("Equipment") && o.attached_to.is_none() => 3,
                    _ if o.has_subtype("Food") => 2,
                    _ if o.name().starts_with("Castle ") => 1,
                    _ => return None,
                };
                Some((i, rank))
            })
            .max_by_key(|&(_, rank)| rank)
            .map(|(i, _)| i)
            .or_else(|| equipped.then_some(pass))
    }

    fn record(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    ) {
        if let Action::PlayLand { card } = action {
            let land = before
                .objects
                .iter()
                .find(|o| o.id == *card)
                .expect("visible land");
            assert!(land.card.is_land());
            self.note(coverage, PLAY_LAND, json!({
                "land":land.name(), "source":land.reference, "origin":land.zone, "player":before.viewer, "turn":before.turn
            }));
        }
        if let Action::AnnounceExile { card } = action {
            self.playing = before
                .adventures
                .iter()
                .find(|permit| {
                    permit.player == before.viewer
                        && permit.object.card == *card
                        && exact(before, permit.object).is_some_and(|o| o.zone == Zone::Exile)
                })
                .map(|permit| (*card, permit.card, permit.player));
        }
        self.stack(coverage, before, after);
        self.permanents(coverage, before, after);
        self.resolution(coverage, before, after);
        if let Action::ChooseHandCard {
            object: Some(picked),
        } = action
            && let Some(choice) = &before.hand_choice
            && choice.kind == HandChoiceKind::ExileNonlandFromHandOrGraveyard
        {
            let card = exact(before, *picked).unwrap();
            assert!(!card.card.is_land());
            assert_eq!(card.owner, before.viewer.other());
            assert!(matches!(card.zone, Zone::Graveyard | Zone::Hand));
            let exiled = after.objects.iter().find(|o| o.id == picked.card).unwrap();
            assert_eq!(exiled.zone, Zone::Exile);
            assert_ne!(exiled.reference, *picked);
            assert!(after.exile_permissions.iter().any(|permit| {
                permit.object == exiled.reference
                    && permit.player == before.viewer
                    && permit.spend_any_color
                    && permit.cast_only
                    && permit.expiry == ExilePlayExpiry::WhileExiled
            }));
            self.note(coverage, URGE, json!({
                "chosen":picked, "card":card.name(), "origin":card.zone, "exiled":exiled.reference,
                "player":before.viewer, "turn":before.turn
            }));
        }
        if let Action::ChooseOutsideCard { index } = action {
            let pool = before
                .outside_choice
                .as_ref()
                .unwrap()
                .pool
                .as_ref()
                .unwrap();
            let picked = pool[usize::from(*index)];
            assert!(!picked.is_creature());
            let p = before.viewer;
            assert_eq!(
                after.players[p.index()].hand_count,
                before.players[p.index()].hand_count + 1
            );
            self.note(
                coverage,
                WISH,
                json!({"spell":picked.name(),"turn":before.turn,"player":p}),
            );
        }
    }
    fn receipts(&self) -> Option<&[Value]> {
        Some(&self.receipts)
    }
}

fn play(pairs: Range<usize>, colors: u8, required: &[&str]) {
    let pool = members(SET, 285);
    let workload: Workload = serde_json::from_str(DECKS).unwrap();
    assert_eq!(workload.pairings.len(), 16);
    let used: BTreeSet<_> = workload
        .pairings
        .iter()
        .flat_map(|p| [&p.p0, &p.p1])
        .collect();
    assert_eq!(used.len(), 32);
    let mut coverage = WorkloadCoverage::default();
    let games = pairs.len() * 4;
    for pair in pairs {
        run_pair::<Eldraine>("eld", &workload, &pool, pair, &mut coverage);
    }
    assert_eq!(coverage.games, games);
    assert_eq!(coverage.private_branches, games);
    assert_eq!(coverage.cast_colors, colors);
    assert!(coverage.events.contains_key(PLAY_LAND));
    for event in required {
        assert!(
            coverage.events.contains_key(event),
            "missing {event}, saw {:?}",
            coverage.events
        );
    }
}

#[test]
fn all_eldraine_cards_and_their_adventure_spells_are_supported() {
    let lists: Value = serde_json::from_str(DECKS).unwrap();
    let main_deck_ids: BTreeSet<_> = lists["decks"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|deck| deck["cards"].as_array().unwrap())
        .map(|row| row["oracle_id"].as_str().unwrap())
        .collect();
    assert_eq!(main_deck_ids.len(), 285);
    let mut adventures = 0;
    for (name, oracle) in members(SET, 285) {
        assert!(
            main_deck_ids.contains(oracle.as_str()),
            "no main deck for {name}"
        );
        let card = Card::from_name(&name).unwrap_or_else(|| panic!("missing {name}"));
        assert_eq!(card.info().oracle_id, Some(oracle.as_str()));
        assert!(card.is_supported(), "gated {name}");
        if let Some((front, spell)) = name.split_once(" // ") {
            assert_eq!(card.identity(), name);
            assert_eq!(card.name(), front);
            assert_eq!(Card::from_name(front), Some(card));
            let inset = card.adventure_spell().unwrap();
            assert!(inset.is_supported(), "gated {spell}");
            assert_eq!(Card::from_name(spell), Some(inset));
            assert_eq!(inset.name(), spell);
            assert_eq!(inset.info().oracle_id, card.info().oracle_id);
            assert_eq!(inset.adventure_parent(), Some(card));
            let mut deck = vec![Card::Forest; 60];
            deck[0] = inset;
            assert!(
                matches!(
                    Game::new(Config {
                        decks: [deck, vec![Card::Forest; 60]],
                        seed: 1,
                        starting_player: Player::P0,
                        deck_rules: DeckRules::Constructed,
                    }),
                    Err(Error::InvalidDeck(reason)) if reason.contains("inset spell")
                ),
                "deck submitted the spell face of {name}"
            );
            adventures += 1;
        } else {
            assert_eq!(card.adventure_spell(), None);
        }
    }
    assert_eq!(adventures, 30);
}

#[test]
fn clovers_wishes_and_adventurers() {
    play(
        0..2,
        0b11111,
        &[ADVENTURE, COPIED, EXILED, REPLAYED, INNKEEPER, WISH],
    );
}
#[test]
fn courts_of_food_and_faeries() {
    play(2..4, 0b10110, &[FOOD, OVEN, CAT, EAT, WALKER, WOLVES]);
}
#[test]
fn adamant_knights_and_castles() {
    play(
        4..6,
        0b01101,
        &[ADAMANT, KNIGHT, GEAR, CASTLE, LAND, HYBRID],
    );
}
#[test]
fn enchanted_artifacts_and_second_draws() {
    play(6..8, 0b11111, &[AURA, X, FREE, SECOND]);
}

#[test]
fn linden_knights_and_the_cauldron() {
    play(8..10, 0b01101, &[GEAR]);
}

#[test]
fn wings_wishes_and_the_loch() {
    play(10..12, 0b01110, &[URGE]);
}

#[test]
fn the_henge_and_the_wilds() {
    play(12..14, 0b11011, &[ADVENTURE]);
}

#[test]
fn three_color_courts_and_five_color_spells() {
    play(14..16, 0b11111, &[FOOD]);
}
