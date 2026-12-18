//! Set-only constructed games. Every receipt refers to an observed transition.
use rustmage::*;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::ops::Range;

#[path = "support/complete_games.rs"]
mod complete_games;
use complete_games::*;

const SET: &str = include_str!("../data/sets/thb.json");
const DECKS: &str = include_str!("../data/decks/thb-set-only.json");

const ESCAPE: &str = "A spell escaped at its printed price";
const GRANT: &str = "Underworld Breach granted an escape cast";
const FUEL: &str = "Escape exiled a group of other cards from the graveyard";
const BIGGER: &str = "An escaped creature entered with counters";
const TITAN: &str = "A Titan was sacrificed on ordinary entry";
const SURVIVE: &str = "A Titan kept its escaped incarnation";
const PILES: &str = "An opponent privately split a library and its owner took one pile";
const GOD: &str = "Devotion changed a God’s creature status";
const DEMIGOD: &str = "A Demigod’s power or toughness changed with devotion";
const DRAIN: &str = "Devotion drained the opponent and gained life";
const AURA: &str = "An Aura became attached";
const SOLDIER: &str = "Attaching an Aura created a Human Soldier";
const CONSTELLATION: &str = "Constellation rewarded an enchantment entry";
const HERO: &str = "A targeted Hero boosted another friendly creature";
const MILL: &str = "A library to graveyard event grew Devourer of Memory";
const SAGA: &str = "A Saga reached another chapter";
const END: &str = "A Saga finished and went to the graveyard";
const LOYALTY: &str = "A planeswalker paid loyalty and resolved an ability";
const GEAR: &str = "Equipment became attached";
const STEP: &str = "An off-turn spell triggered damage and scry";
const PILGRIM: &str = "A search found a named planeswalker";
const TOKEN: &str = "A creature token was created";

fn exact(view: &Observation, object: ObjectRef) -> Option<&ObjectView> {
    view.objects.iter().find(|o| o.reference == object)
}
fn body(view: &Observation) -> impl Iterator<Item = &ObjectView> {
    view.objects
        .iter()
        .filter(|o| o.zone == Zone::Battlefield && !o.phased_out)
}
fn completed<'a>(before: &'a Observation, after: &Observation) -> Option<&'a SpellView> {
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
fn arrives(view: &Observation, card: CardId, destination: Zone) -> Option<&ObjectView> {
    view.objects
        .iter()
        .find(|o| o.id == card && o.zone == destination)
}

// These decks use only single-color mana symbols and have no devotion modifiers.
// Count printed symbols separately from the engine's devotion calculation.
fn pips(view: &Observation, controller: Player, colors: u8) -> i128 {
    let symbols = ["{W}", "{U}", "{B}", "{R}", "{G}"];
    body(view)
        .filter(|o| o.controller == controller)
        .map(|o| {
            let cost = o.card.info().mana_cost;
            symbols
                .iter()
                .enumerate()
                .filter(|(i, _)| colors & (1 << i) != 0)
                .map(|(_, symbol)| cost.matches(*symbol).count() as i128)
                .sum::<i128>()
        })
        .sum()
}

#[derive(Default)]
struct Theros {
    receipts: Vec<Value>,
}

impl Theros {
    fn note(&mut self, coverage: &mut Coverage, event: &'static str, evidence: Value) {
        coverage.note(event);
        self.receipts
            .push(json!({"event":event,"evidence":evidence}));
    }

    fn track_casts(&mut self, coverage: &mut Coverage, before: &Observation, after: &Observation) {
        for spell in &after.stack {
            if spell.kind != StackKind::Spell
                || spell.is_copy
                || before.stack.iter().any(|s| s.id == spell.id)
            {
                continue;
            }
            let Some(cast) = spell.cast.as_ref() else {
                continue;
            };
            let event = match cast.method {
                CastMethod::Escape => ESCAPE,
                CastMethod::GrantedEscape(_) => GRANT,
                _ => continue,
            };
            let (source, card) = spell.source_identity().unwrap();
            assert_eq!(cast.origin, Zone::Graveyard);
            assert_eq!(cast.caster, spell.controller);
            assert!(exact(after, source).unwrap().escaped);
            self.note(
                coverage,
                event,
                json!({"spell":card.name(),"source":source,"method":cast.method,
                "payment":cast.payment,"turn":after.turn,"caster":cast.caster}),
            );
        }

        if let Some(costs) = &before.cast_costs
            && let Some(count) = costs.clauses.iter().find_map(|c| match c.clause {
                CastCostClause::Escape(n) if !c.paid => Some(n),
                _ => None,
            })
        {
            let exiled: Vec<_> = before
                .objects
                .iter()
                .filter(|o| o.zone == Zone::Graveyard && o.owner == before.viewer)
                .filter(|o| arrives(after, o.id, Zone::Exile).is_some())
                .map(|o| o.reference)
                .collect();
            if !exiled.is_empty() {
                assert_eq!(exiled.len(), usize::from(count));
                self.note(
                    coverage,
                    FUEL,
                    json!({"objects":exiled,"turn":after.turn,"caster":before.viewer}),
                );
            }
        }
    }

    fn track_objects(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
    ) {
        for o in body(after) {
            let previous = exact(before, o.reference).filter(|o| o.zone == Zone::Battlefield);
            let name = o.card.name();
            if let Some(host) = o.attached_to
                && previous.is_none_or(|old| old.attached_to != Some(host))
                && let Some(bearer) = exact(after, host)
                && (o.has_subtype("Aura") || o.has_subtype("Equipment"))
            {
                let kind = if o.has_subtype("Aura") { AURA } else { GEAR };
                self.note(
                    coverage,
                    kind,
                    json!({"card":name,"object":o.reference,"bearer":bearer.card.name(),
                    "recipient":host,"turn":after.turn}),
                );
            }
            if previous.is_none() && o.is_token() && o.is_creature() {
                self.note(
                    coverage,
                    TOKEN,
                    json!({"card":name,"token":o.reference,"turn":after.turn}),
                );
            }
            if o.escaped
                && previous.is_none()
                && o.is_creature()
                && o.counters.get(CounterKind::PlusOne) > 0
            {
                self.note(
                    coverage,
                    BIGGER,
                    json!({"card":name,"object":o.reference,"turn":after.turn,
                    "counters":o.counters.get(CounterKind::PlusOne)}),
                );
            }
            let Some(old) = previous else {
                continue;
            };
            if o.card.has_subtype("God")
                && old.is_creature() != o.is_creature()
                && old.controller == o.controller
            {
                let colors = o.card.colors();
                let threshold = if colors.count_ones() == 1 { 5 } else { 7 };
                let a = pips(before, o.controller, colors);
                let b = pips(after, o.controller, colors);
                if (a >= threshold) == old.is_creature() && (b >= threshold) == o.is_creature() {
                    self.note(coverage,GOD,json!({"card":name,"object":o.reference,"turn":after.turn,
                        "before":a,"after":b,"threshold":threshold,"became_creature":o.is_creature()}));
                }
            }
            if o.has_subtype("Demigod")
                && old.counters == o.counters
                && old.controller == o.controller
            {
                let (a, b) = if matches!(
                    name,
                    "Daxos, Blessed by the Sun" | "Tymaret, Chosen from Death"
                ) {
                    (old.toughness, o.toughness)
                } else {
                    (old.power, o.power)
                };
                let colors = o.card.colors();
                let was = pips(before, o.controller, colors);
                let now = pips(after, o.controller, colors);
                if a != b && b - a == now - was {
                    self.note(
                        coverage,
                        DEMIGOD,
                        json!({"card":name,"object":o.reference,"before":a,"after":b,
                        "devotion_before":was,"devotion_after":now,"turn":after.turn}),
                    );
                }
            }
            if o.has_subtype("Saga")
                && o.counters.get(CounterKind::Lore) > old.counters.get(CounterKind::Lore)
            {
                self.note(
                    coverage,
                    SAGA,
                    json!({"card":name,"object":o.reference,
                    "chapter":o.counters.get(CounterKind::Lore),"turn":after.turn}),
                );
            }
        }
    }

    fn track_resolution(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
    ) {
        let Some(item) = completed(before, after) else {
            return;
        };
        let Some((source, card)) = item.source_identity() else {
            return;
        };
        let name = card.name();
        let p = item.controller;
        let me = p.index();
        let them = p.other().index();
        let change = |event, extra: Value| {
            (
                event,
                json!({"card":name,"source":source,"packet":item.id,
            "turn":before.turn,"controller":p,"result":extra}),
            )
        };
        if let StackKind::ActivatedAbility { ability } = item.kind
            && card.info().type_line.contains("Planeswalker")
            && before.players[me].loyalty_ability_activated_this_turn
        {
            let (event, details) = change(LOYALTY, json!({"ability":ability}));
            self.note(coverage, event, details);
        }
        let StackKind::TriggeredAbility { ability } = item.kind else {
            return;
        };
        let old = exact(before, source);
        let new = exact(after, source);
        let result = match name {
            "Gray Merchant of Asphodel" => {
                let gain = after.players[me].life - before.players[me].life;
                let loss = before.players[them].life - after.players[them].life;
                if loss > 0 && loss == gain && loss == pips(before, p, 4) {
                    Some(change(DRAIN, json!({"gain":gain,"loss":loss})))
                } else {
                    None
                }
            }
            "Uro, Titan of Nature's Wrath" | "Kroxa, Titan of Death's Hunger" if ability == 0 => {
                if old.is_some_and(|o| o.escaped)
                    && new.is_some_and(|o| o.escaped && o.zone == Zone::Battlefield)
                {
                    Some(change(SURVIVE, json!({"escaped":true})))
                } else if old.is_some_and(|o| !o.escaped && o.zone == Zone::Battlefield)
                    && let Some(grave) = arrives(after, source.card, Zone::Graveyard)
                {
                    Some(change(TITAN, json!({"graveyard":grave.reference})))
                } else {
                    None
                }
            }
            "Devourer of Memory" => {
                if let (Some(a), Some(b)) = (old, new)
                    && b.power == a.power + 1
                    && b.toughness == a.toughness + 1
                    && b.keywords.contains(Keywords::CANT_BE_BLOCKED)
                {
                    Some(change(MILL, json!({"before":a.power,"after":b.power})))
                } else {
                    None
                }
            }
            "Siona, Captain of the Pyleas" if ability == 1 => body(after)
                .find(|o| {
                    o.controller == p
                        && o.is_token()
                        && o.has_subtype("Human")
                        && o.has_subtype("Soldier")
                        && exact(before, o.reference).is_none()
                })
                .map(|o| change(SOLDIER, json!({"token":o.reference}))),
            "Archon of Sun's Grace"
            | "Setessan Champion"
            | "Pious Wayfarer"
            | "Eutropia the Twice-Favored" => {
                let rewarded = body(after).find(|o| {
                    if let Some(was) = exact(before, o.reference) {
                        o.is_creature()
                            && (o.power > was.power
                                || o.counters.get(CounterKind::PlusOne)
                                    > was.counters.get(CounterKind::PlusOne))
                    } else {
                        o.is_token() && o.controller == p && o.has_subtype("Pegasus")
                    }
                });
                rewarded.map(|o| {
                    change(
                        CONSTELLATION,
                        json!({"reward":o.reference,
                    "power":o.power,"toughness":o.toughness,"token":o.is_token()}),
                    )
                })
            }
            "Hero of the Pride"
            | "Hero of the Games"
            | "Heroes of the Revel"
            | "Hero of the Nyxborn" => body(after)
                .find(|o| {
                    o.controller == p
                        && o.is_creature()
                        && o.reference != source
                        && exact(before, o.reference)
                            .is_some_and(|a| o.power == a.power + 1 && a.toughness == o.toughness)
                })
                .map(|o| change(HERO, json!({"ally":o.reference,"power":o.power}))),
            "Ashiok's Forerunner" | "Elspeth's Devotee" => {
                let wanted = if name == "Ashiok's Forerunner" {
                    "Ashiok, Sculptor of Fears"
                } else {
                    "Elspeth, Undaunted Hero"
                };
                after
                    .objects
                    .iter()
                    .find(|o| {
                        o.zone == Zone::Hand
                            && o.owner == p
                            && o.card.name() == wanted
                            && exact(before, o.reference).is_none()
                    })
                    .map(|o| change(PILGRIM, json!({"found":o.reference,"name":wanted})))
            }
            _ if card.has_subtype("Saga") => old
                .filter(|o| o.zone == Zone::Battlefield && o.counters.get(CounterKind::Lore) >= 3)
                .filter(|_| arrives(after, source.card, Zone::Graveyard).is_some())
                .map(|o| change(END, json!({"chapter":o.counters.get(CounterKind::Lore)}))),
            _ => None,
        };
        if let Some((event, facts)) = result {
            self.note(coverage, event, facts);
        }
    }
}

impl Mechanics for Theros {
    fn preferred_action(&self, before: &Observation, actions: &[Action]) -> Option<usize> {
        let pass = actions.iter().position(|a| matches!(a, Action::Pass))?;
        let mine = before.active == before.viewer;
        let main = mine && matches!(before.step, Step::Main1 | Step::Main2);
        // Leave mana available for the main phase instead of activating
        // repeatable abilities on upkeep and again after drawing.
        if mine
            && (matches!(before.step, Step::Upkeep | Step::Draw)
                || before
                    .stack
                    .last()
                    .is_some_and(|s| s.controller == before.viewer))
        {
            return Some(pass);
        }
        if actions.iter().any(|a| matches!(a, Action::PlayLand { .. })) {
            return None;
        }
        if let Some(index) = actions
            .iter()
            .position(|a| {
                matches!(
                    a,
                    Action::AnnounceEscape {
                        granted: Some(_),
                        ..
                    }
                )
            })
            .or_else(|| {
                actions
                    .iter()
                    .position(|a| matches!(a, Action::AnnounceEscape { .. }))
            })
        {
            return Some(index);
        }

        if !mine || !before.stack.is_empty() {
            return None;
        }
        // Give higher-cost spells a chance before cheaper spells use the mana.
        // A flash payoff in play makes it worth keeping flash spells for
        // the opponent's turn. This only consults visible cards and actions.
        let cast_card = |a: &Action| match a {
            Action::AnnounceCast { card }
            | Action::BeginCast { card, .. }
            | Action::Cast { card, .. } => arrives(before, *card, Zone::Hand),
            _ => None,
        };
        let wait = body(before).any(|o| {
            o.controller == before.viewer
                && matches!(o.name(), "Mischievous Chimera" | "Dreamstalker Manticore")
        });
        let mut hold = false;
        let priority = actions
            .iter()
            .enumerate()
            .filter_map(|(i, a)| {
                let card = cast_card(a)?.card;
                if wait && (card.is_instant() || card.keywords().contains(Keywords::FLASH)) {
                    hold = true;
                    return None;
                }
                // A temporary escape grant needs a spell plus three other cards.
                if card.name() == "Underworld Breach"
                    && (before
                        .objects
                        .iter()
                        .filter(|o| o.zone == Zone::Graveyard && o.owner == before.viewer)
                        .count()
                        < 4
                        || body(before)
                            .filter(|o| o.controller == before.viewer && o.card.is_land())
                            .count()
                            < 3)
                {
                    hold = true;
                    return None;
                }
                Some((
                    i,
                    (
                        card.fixed_mana_value(),
                        matches!(a, Action::AnnounceCast { .. }),
                    ),
                ))
            })
            .max_by_key(|(_, value)| *value);
        if let Some((i, _)) = priority {
            return Some(i);
        }
        if hold {
            return Some(pass);
        }
        if main {
            // The Equipment in these lists have equip as their last ability.
            return actions
                .iter()
                .enumerate()
                .filter_map(|(i, a)| {
                    let Action::AnnounceActivate { card, ability, .. } = a else {
                        return None;
                    };
                    let o = arrives(before, *card, Zone::Battlefield)?;
                    (o.has_subtype("Equipment") && o.attached_to.is_none()).then_some((i, *ability))
                })
                .max_by_key(|&(_, ability)| ability)
                .map(|(i, _)| i);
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
        self.track_casts(coverage, before, after);
        self.track_objects(coverage, before, after);
        self.track_resolution(coverage, before, after);

        if let Action::ChooseLibraryPile { pile } = action {
            let split = before.library_piles.as_ref().unwrap();
            let p = before.viewer.index();
            assert!(split.choosing && split.face_down.is_none());
            assert_eq!(split.controller, before.viewer);
            let taken = match pile {
                LibraryPile::FaceUp => split.face_up.len(),
                LibraryPile::FaceDown => split.face_down_count,
                _ => unreachable!("Atris is the only partition in these games"),
            };
            assert_eq!(
                after.players[p].hand_count,
                before.players[p].hand_count + taken
            );
            self.note(
                coverage,
                PILES,
                json!({"turn":before.turn,"chosen":pile,"taken":taken,
                "public":split.face_up.len(),"hidden":split.face_down_count}),
            );
        }
        if let Some(packet) = after.resolving.as_ref()
            && let Some((source, card)) = packet.source_identity()
            && card.name() == "Mischievous Chimera"
            && after.library_choice.is_some()
            && before.library_choice.is_none()
            && packet.controller != before.active
        {
            let other = before.active.index();
            assert_eq!(before.players[other].life, after.players[other].life + 1);
            self.note(
                coverage,
                STEP,
                json!({"source":source,"turn":before.turn,"opponent":before.active}),
            );
        }
    }

    fn receipts(&self) -> Option<&[Value]> {
        Some(&self.receipts)
    }
}

fn matches(pairs: Range<usize>, colors: u8, required: &[&str]) {
    let pool = members(SET, 273);
    let workload: Workload = serde_json::from_str(DECKS).unwrap();
    assert_eq!(workload.pairings.len(), 8);
    let used: BTreeSet<_> = workload
        .pairings
        .iter()
        .flat_map(|p| [&p.p0, &p.p1])
        .collect();
    assert_eq!(used.len(), 16);
    let mut coverage = WorkloadCoverage::default();
    let games = pairs.len() * 4;
    for pair in pairs {
        run_pair::<Theros>("thb", &workload, &pool, pair, &mut coverage);
    }
    assert_eq!(coverage.games, games);
    assert_eq!(coverage.private_branches, games);
    for event in required {
        assert!(
            coverage.events.contains_key(event),
            "missing {event}, saw {:?}",
            coverage.events
        );
    }
    assert_eq!(coverage.cast_colors, colors);
}

#[test]
fn every_theros_beyond_death_identity_is_playable() {
    for (name, oracle) in members(SET, 273) {
        let card = Card::from_name(&name).unwrap_or_else(|| panic!("missing {name}"));
        assert_eq!(card.info().oracle_id, Some(oracle.as_str()));
        assert!(card.is_supported(), "gated {name}");
    }
}

#[test]
fn theros_devotion_and_escape() {
    matches(
        0..2,
        0b10111,
        &[
            GOD, DEMIGOD, DRAIN, FUEL, ESCAPE, BIGGER, PILES, MILL, TOKEN,
        ],
    );
}
#[test]
fn theros_constellation_and_heroes() {
    matches(2..4, 0b11101, &[AURA, CONSTELLATION, SOLDIER, HERO, TITAN]);
}
#[test]
fn theros_planeswalkers_and_titans() {
    matches(4..6, 0b11111, &[ESCAPE, GRANT, LOYALTY, SURVIVE, PILGRIM]);
}
#[test]
fn theros_sagas_gods_and_artifacts() {
    matches(6..8, 0b11010, &[GOD, SAGA, END, GEAR, STEP]);
}
