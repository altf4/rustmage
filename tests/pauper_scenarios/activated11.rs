//! Delayed effects, specific token characteristics, and the optional untap rule.
use crate::flows::{advance, apply_raw_and_index, attack, choose_targets, tokens};

use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;

fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn exact_cost(g: &mut Game, payment: Mana, start: Action) {
    if let Some(i) = payment.iter().position(|x| *x > 0) {
        let mut short = payment;
        short[i] -= 1;
        g.state.players[0].mana = short;
        reject(g, start.clone());
    }
    g.state.players[0].mana = payment;
    apply_raw_and_index(g, start);
}

const Q: Player = Player::P1;

fn end_step(g: &mut Game) {
    g.begin_step(Step::End);
    g.prepare_triggers();
    assert_eq!(g.state.stack.len(), 1);
    settle(g);
}

fn commit(g: &mut Game) {
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
    assert_eq!(g.state.stack.len(), 1);
}

fn created(g: &Game, idx: u16) -> Vec<CardId> {
    tokens(g, P, Card::from_catalogue_id(idx))
}

#[test]
fn delayed_creatures_wait_for_the_next_end_step() {
    for (name, mana, index, token, subtype, color) in [
        (
            "Giant Caterpillar",
            [0, 0, 0, 0, 1, 0],
            16005,
            "Butterfly",
            "Insect",
            16,
        ),
        (
            "Transluminant",
            [1, 0, 0, 0, 0, 0],
            5342,
            "Spirit Token",
            "Spirit",
            1,
        ),
    ] {
        let mut g = scenario(P);
        let card = put(&mut g, P, name, Zone::Battlefield);
        exact_cost(&mut g, mana, activate(card, 0));
        commit(&mut g);
        assert_eq!(g.object_view(card).zone, Zone::Graveyard);
        settle(&mut g);
        assert!(created(&g, index).is_empty());
        end_step(&mut g);
        let result = created(&g, index);
        assert_eq!(result.len(), 1);
        let id = result[0];
        assert_eq!(g.object_view(id).card.name(), token);
        assert!(g.has_subtype(id, subtype));
        assert_eq!(g.object_view(id).colors, color);
        assert_eq!(stats(&g, id), (1, 1));
        assert_eq!(g.keywords(id), Keywords::FLYING);
    }
}

#[test]
fn tokens_have_their_exact_names_colors_kinds_and_abilities() {
    for (name, mana, index, token, subtype, color, pt, kw) in [
        (
            "Icatian Crier",
            [1, 0, 0, 0, 0, 1],
            16006,
            "Citizen Token",
            "Citizen",
            1,
            (1, 1),
            Keywords::NONE,
        ),
        (
            "Renowned Weaver",
            [0, 0, 0, 0, 1, 1],
            16007,
            "Spider Token",
            "Spider",
            16,
            (1, 3),
            Keywords::REACH,
        ),
        (
            "Wall of Kelp",
            [0, 2, 0, 0, 0, 0],
            16009,
            "Kelp",
            "Plant",
            2,
            (0, 1),
            Keywords::DEFENDER,
        ),
        (
            "Sparkspitter",
            [0, 0, 0, 1, 0, 0],
            16010,
            "Spark Elemental",
            "Elemental",
            8,
            (3, 1),
            Keywords::HASTE.union(Keywords::TRAMPLE),
        ),
    ] {
        let mut g = scenario(P);
        let card = put(&mut g, P, name, Zone::Battlefield);
        let discard = matches!(index, 16006 | 16010);
        if discard {
            reject(&mut g, activate(card, 0));
        }
        let hand = put(&mut g, P, "Forest", Zone::Hand);
        exact_cost(&mut g, mana, activate(card, 0));
        if discard {
            let object = g.object_ref(hand);
            apply_raw_and_index(&mut g, Action::ChooseAdditionalCost { object });
        }
        commit(&mut g);
        if discard {
            assert_eq!(g.object_view(hand).zone, Zone::Graveyard);
        }
        if index == 16007 {
            assert_eq!(g.object_view(card).zone, Zone::Graveyard);
        } else {
            assert!(g.object_view(card).tapped);
        }
        if index == 16009 {
            assert_eq!(g.keywords(card), Keywords::DEFENDER);
        }
        settle(&mut g);
        let result = created(&g, index);
        assert_eq!(result.len(), if index == 16006 { 2 } else { 1 });
        for id in result {
            let v = g.object_view(id);
            assert!(v.is_token());
            assert_eq!(v.kinds, if index == 16007 { 33 } else { 1 });
            assert_eq!(v.card.name(), token);
            assert_eq!(v.colors, color);
            assert!(g.has_subtype(id, subtype));
            if index == 16009 {
                assert!(g.has_subtype(id, "Wall"));
            }
            assert_eq!(stats(&g, id), pt);
            assert_eq!(g.keywords(id), kw);
        }
        if index == 16010 {
            end_step(&mut g);
            assert!(created(&g, index).is_empty());
        }
    }
}

#[test]
fn the_apprentice_can_sacrifice_the_new_homunculus() {
    let mut g = scenario(P);
    let card = put(&mut g, P, "Stitcher's Apprentice", Zone::Battlefield);
    let other = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    exact_cost(&mut g, [0, 1, 0, 0, 0, 1], activate(card, 0));
    commit(&mut g);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    let result = created(&g, 16008);
    assert_eq!(result.len(), 1);
    let token = result[0];
    assert_eq!(g.object_view(token).colors, 2);
    assert!(g.has_subtype(token, "Homunculus"));
    assert_eq!(stats(&g, token), (2, 2));
    let object = g.object_ref(other);
    reject(&mut g, Action::Sacrifice { object });
    for sacrifice in [card, token] {
        let mut child = g.clone();
        let object = g.object_ref(sacrifice);
        apply_raw_and_index(&mut child, Action::Sacrifice { object });
        settle(&mut child);
        assert_eq!(created(&child, 16008).is_empty(), sacrifice == token);
        assert_eq!(
            child.object_view(card).zone,
            if sacrifice == token {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
    }
}

#[test]
fn an_optional_untap_controls_the_artifact_lock() {
    let mut g = scenario(P);
    let card = put(&mut g, P, "Phyrexian Gremlins", Zone::Battlefield);
    let bow = put(&mut g, Q, "Short Bow", Zone::Battlefield);
    apply_raw_and_index(&mut g, activate(card, 0));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(card),
        },
    );
    choose_targets(&mut g, &[Target::Card(bow)]);
    commit(&mut g);
    settle(&mut g);
    assert!(g.object_view(card).tapped && g.object_view(bow).tapped);
    g.state.active = Q;
    assert!(!g.untap_active_player());
    assert!(g.object_view(bow).tapped);
    g.state.active = P;
    assert!(g.untap_active_player());
    for accept in [true, false] {
        let mut child = g.clone();
        apply_raw_and_index(&mut child, Action::ChooseOptional { accept });
        assert_eq!(child.object_view(card).tapped, !accept);
        child.state.active = Q;
        assert!(!child.untap_active_player());
        assert_eq!(child.object_view(bow).tapped, !accept);
    }
}

#[test]
fn the_end_step_affects_only_the_original_attacker() {
    for (name, mana, zone) in [
        ("Dark Maze", [0; 6], Zone::Exile),
        ("Varchild's Crusader", [0; 6], Zone::Graveyard),
        ("Pyric Salamander", [0, 0, 0, 1, 0, 0], Zone::Graveyard),
    ] {
        let mut g = scenario(P);
        let attacker = put(&mut g, P, name, Zone::Battlefield);
        let wall = put(&mut g, Q, "Wall of Wood", Zone::Battlefield);
        let blocker = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        if name == "Dark Maze" {
            let mut before = g.clone();
            advance(&mut before, |g| g.state.pending == Pending::Attackers);
            reject(&mut before, Action::Attack { card: attacker });
        }
        exact_cost(&mut g, mana, activate(attacker, 0));
        commit(&mut g);
        settle(&mut g);
        if name == "Pyric Salamander" {
            assert_eq!(stats(&g, attacker), (2, 1));
        }
        let mut combat = g.clone();
        attack(&mut combat, attacker);
        advance(&mut combat, |g| g.state.pending == Pending::Blockers);
        if name == "Varchild's Crusader" {
            reject(&mut combat, Action::Block { attacker, blocker });
            act(
                &mut combat,
                Action::Block {
                    attacker,
                    blocker: wall,
                },
            );
        }
        let mut returned = g.clone();
        returned.move_object(attacker, Zone::Hand);
        returned.move_object(attacker, Zone::Battlefield);
        end_step(&mut returned);
        assert_eq!(returned.object_view(attacker).zone, Zone::Battlefield);
        end_step(&mut g);
        assert_eq!(g.object_view(attacker).zone, zone);
    }
}
