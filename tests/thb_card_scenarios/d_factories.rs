//! Printed TTHB tokens, including the four shared factories.
use crate::support::*;
use crate::thb::branch;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

#[test]
fn the_shared_human_soldier_has_no_rules_abilities() {
    let p = Player::P0;
    let mut g = scenario(p);
    let human = Card::from_catalogue_id(5241);
    g.create_tokens(p, human, 1, false);
    let id = g.controlled_token_ids(p).next().unwrap();
    let view = g.object_view(id);
    assert_eq!(view.card, human);
    assert!(view.has_subtype("Human") && view.has_subtype("Soldier"));
    assert!(
        !g.object_has_rules_abilities(id),
        "Human Soldier is a vanilla 1/1"
    );
}

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn token(g: &mut Game, p: Player, index: u16) -> CardId {
    let factory = Card::from_catalogue_id(index);
    g.create_tokens(p, factory, 1, false);
    g.controlled_token_ids(p)
        .find(|&id| g.object_view(id).card == factory)
        .unwrap()
}

#[test]
fn every_fixed_creature_has_its_own_color_types_base_stats_and_abilities() {
    let mut g = scenario(P);
    for (index, types, color, size, keywords, abilities) in [
        (10344, "Goat", 1, (0, 1), Keywords::NONE, false),
        (5241, "Human Soldier", 1, (1, 1), Keywords::NONE, false),
        (10345, "Pegasus", 1, (2, 2), Keywords::FLYING, true),
        (10346, "Kraken", 2, (8, 8), Keywords::HEXPROOF, true),
        (10347, "Reflection", 2, (3, 2), Keywords::NONE, false),
        (10348, "Tentacle", 2, (1, 1), Keywords::NONE, false),
        (5258, "Zombie", 4, (2, 2), Keywords::NONE, false),
        (10350, "Satyr", 8, (1, 1), Keywords::CANT_BLOCK, true),
        (8115, "Spider", 16, (1, 2), Keywords::REACH, true),
        (5412, "Wolf", 16, (2, 2), Keywords::NONE, false),
        (10351, "Nightmare", 6, (2, 3), Keywords::NONE, true),
        (10353, "Wall", 0, (0, 4), Keywords::DEFENDER, true),
    ] {
        let id = token(&mut g, P, index);
        let v = g.object_view(id);
        assert_eq!(v.name(), format!("{types} Token"));
        assert_eq!(
            (v.kinds, v.colors, v.keywords),
            (if types == "Wall" { 17 } else { 1 }, color, keywords)
        );
        assert!(v.is_token() && !v.tapped && v.controller == P);
        assert!(types.split_whitespace().all(|name| v.has_subtype(name)));
        assert_eq!(stats(&g, id), size);
        assert_eq!(g.object_has_rules_abilities(id), abilities, "{types}");
    }
}

fn declare(g: &mut Game) {
    g.begin_step(Step::BeginCombat);
    act(g, Action::Pass);
    act(g, Action::Pass);
    assert_eq!(g.state.pending, Pending::Attackers);
}

#[test]
fn elemental_keeps_its_copiable_x_and_can_attack_immediately_while_a_wall_cannot() {
    let mut g = scenario(P);
    let wall = token(&mut g, P, 10353);
    g.state.objects[wall as usize].summoning_sick = false;
    let elemental = Card::from_catalogue_id(10349);
    for power in [1, 7] {
        let size = copies::SampledTokenSize::new(power).with_toughness(1);
        g.stage_copy_creation(P, CopyRecipe::new(elemental).with_sampled_size(size), 1);
    }
    let ids: Vec<_> = g.controlled_token_ids(P).filter(|&id| id != wall).collect();
    assert_eq!(ids.len(), 2);
    declare(&mut g);
    reject(&mut g, Action::Attack { card: wall });
    for (card, power) in ids.into_iter().zip([1, 7]) {
        let view = g.object_view(card);
        assert_eq!(view.name(), "Elemental Token");
        assert!(view.has_subtype("Elemental"));
        assert_eq!((view.colors, view.kinds), (8, 1));
        assert_eq!(view.keywords, Keywords::TRAMPLE.union(Keywords::HASTE));
        assert_eq!(stats(&g, card), (power, 1));
        assert_eq!(g.counter_count(card, CounterKind::PlusOne), 0);
        act(&mut g, Action::Attack { card });
    }
}

#[test]
fn nightmare_exiles_two_opposing_cards_on_either_declaration_even_if_it_leaves() {
    for attacking in [true, false] {
        let active = if attacking { P } else { Q };
        let mut g = scenario(active);
        let own = g.state.players[P.index()].library.clone();
        let opposing = g.state.players[Q.index()].library.clone();
        let nightmare = token(&mut g, P, 10351);
        let satyr = token(&mut g, P, 10350);
        let bear = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        g.state.objects[nightmare as usize].summoning_sick = false;
        declare(&mut g);
        let attacker = if attacking { nightmare } else { bear };
        act(&mut g, Action::Attack { card: attacker });
        act(&mut g, Action::FinishAttackers);
        if !attacking {
            act(&mut g, Action::Pass);
            act(&mut g, Action::Pass);
            reject(
                &mut g,
                Action::Block {
                    blocker: satyr,
                    attacker,
                },
            );
            branch(
                &mut g,
                Action::Block {
                    blocker: nightmare,
                    attacker,
                },
            );
            act(&mut g, Action::FinishBlockers);
        }
        assert_eq!(g.state.players[Q.index()].library, opposing);
        assert_eq!(g.state.stack.len(), 1);
        g.move_object(nightmare, Zone::Graveyard);
        g.state_based_actions();
        settle(&mut g);
        let (rest, exiled) = opposing.split_at(opposing.len() - 2);
        assert_eq!(g.state.players[P.index()].library, own);
        assert_eq!(&g.state.players[Q.index()].library[..], rest);
        for &card in exiled {
            assert_eq!(g.object_view(card).zone, Zone::Exile);
        }
        assert!(g.observe(P).exile_permissions.is_empty());
    }
}

#[test]
fn tapped_gold_sacrifices_for_one_of_five_colors_without_using_the_stack() {
    let mut g = scenario(P);
    let gold = token(&mut g, P, 10352);
    let view = g.object_view(gold);
    assert_eq!(view.name(), "Gold Token");
    assert_eq!((view.kinds, view.colors), (16, 0));
    assert!(view.has_subtype("Gold"));
    g.state.objects[gold as usize].tapped = true;
    g.state.players[0].mana = [0; 6];
    for color in 0..6 {
        let mut child = g.clone();
        let mut production = [0; 6];
        production[color] = 1;
        let action = Action::ActivateMana {
            card: gold,
            ability: 0,
            counter_payment: Counters::default(),
            payment: [0; 6],
            production,
        };
        if color == 5 {
            reject(&mut child, action);
            continue;
        }
        branch(&mut child, action.clone());
        assert!(child.state.stack.is_empty());
        assert_eq!(child.state.players[0].mana, production);
        assert!(child.controlled_token_ids(P).next().is_none());
        reject(&mut child, action);
    }
}
