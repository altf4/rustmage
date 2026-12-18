//! Triggered combat and card draws, heroic spells and power checks.
use super::a_constellation::{target, tokens};
use super::a_creatures::{cleanup, declare, passes};
use super::a_devotion::order;
use super::a_grave::play;
use crate::support::*;
use crate::thb::{aim, branch};
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

#[test]
fn bearers_reward_each_other_declared_attacker_but_not_a_token_entering_attacking() {
    let p = Player::P0;
    let mut g = scenario(p);
    let bearers = play(&mut g, p, "Glory Bearers");
    g.grant_keyword_effects(&[bearers], g.object_ref(bearers), Keywords::HASTE);
    put(&mut g, p.other(), "Glory Bearers", Zone::Battlefield);
    let squee = put(&mut g, p, "Squee, Dubious Monarch", Zone::Battlefield);
    let bear = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let idle = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    declare(&mut g, &[bearers, bear, squee]);
    order(&mut g);
    assert_eq!(g.state.stack.len(), 3);
    settle(&mut g);
    assert_eq!(stats(&g, bearers), (3, 4));
    assert_eq!(stats(&g, idle), (3, 3));
    assert_eq!(stats(&g, bear), (2, 3));
    assert_eq!(stats(&g, squee), (2, 3));
    let goblin = &tokens(&g, p, 5324)[0];
    assert!(goblin.attacking);
    assert_eq!((goblin.power, goblin.toughness), (1, 1));
    cleanup(&mut g);
    assert_eq!(stats(&g, bear), (2, 2));
}

#[test]
fn each_hero_boosts_the_current_team_on_each_own_targeted_cast() {
    let p = Player::P1;
    for (name, power, toughness) in [("Hero of the Pride", 2, 2), ("Hero of the Winds", 1, 4)] {
        let mut g = scenario(p);
        let hero = play(&mut g, p, name);
        assert_eq!(g.keywords(hero).contains(Keywords::FLYING), power == 1);
        let ally = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        let foe = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
        let hostile = put(&mut g, p.other(), "Giant Growth", Zone::Hand);
        let mut other = g.clone();
        act(&mut other, Action::Pass);
        cast(&mut other, hostile, Some(Target::Card(hero)));
        assert_eq!(other.state.stack.len(), 1);
        settle(&mut other);
        assert_eq!(stats(&other, ally), (2, 2));

        let aura = put(&mut g, p, "Indomitable Will", Zone::Hand);
        cast(&mut g, aura, Some(Target::Card(hero)));
        assert_eq!(g.state.stack.len(), 2);
        passes(&mut g);
        assert_eq!(stats(&g, hero), (power + 1, toughness));
        let late = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        settle(&mut g);
        assert_eq!(stats(&g, ally), (3, 2));
        assert_eq!(stats(&g, late), (2, 2));
        let tactics = put(&mut g, p, "Phalanx Tactics", Zone::Hand);
        act(&mut g, Action::AnnounceCast { card: tactics });
        reject(&mut g, target(foe));
        aim(&mut g, Target::Card(hero));
        pay(&mut g);
        assert_eq!(g.state.stack.len(), 2);
        passes(&mut g);
        assert_eq!(stats(&g, ally), (4, 2));
        assert_eq!(stats(&g, late), (3, 2));
        let mut illegal = g.clone();
        illegal.change_controller(illegal.object_ref(hero), p.other());
        settle(&mut illegal);
        assert_eq!(stats(&illegal, ally), (4, 2));
        settle(&mut g);
        assert_eq!(stats(&g, hero), (power + 5, toughness + 3));
        assert_eq!(stats(&g, ally), (5, 3));
        assert_eq!(stats(&g, late), (4, 3));
        assert_eq!(stats(&g, foe), (2, 2));
        cleanup(&mut g);
        assert_eq!(stats(&g, hero), (power + 1, toughness + 2));
        assert_eq!(stats(&g, ally), (2, 2));
    }
}

#[test]
fn choosing_a_hero_as_the_new_target_of_a_spell_copy_is_not_a_cast() {
    let p = Player::P0;
    let mut g = scenario(p);
    let hero = put(&mut g, p, "Hero of the Pride", Zone::Battlefield);
    let ally = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    play(&mut g, p, "Galvanic Iteration");
    let spell = put(&mut g, p, "Giant Growth", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(ally)));
    passes(&mut g);
    branch(
        &mut g,
        Action::SetStackTarget {
            index: 0,
            target: Target::Card(hero),
        },
    );
    act(&mut g, Action::FinishStackTargets);
    assert!(g.state.stack.last().unwrap().is_copy);
    assert_eq!(g.state.stack.len(), 2);
    settle(&mut g);
    for id in [hero, ally] {
        assert_eq!(stats(&g, id), (5, 5));
    }
}

#[test]
fn taranika_untaps_another_attacker_and_changes_only_its_base_stats() {
    let p = Player::P1;
    let mut g = scenario(p);
    let veteran = play(&mut g, p, "Taranika, Akroan Veteran");
    g.grant_keyword_effects(&[veteran], g.object_ref(veteran), Keywords::HASTE);
    let ally = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    g.add_counter(ally, CounterKind::PlusOne, 1);
    let foe = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    declare(&mut g, &[veteran, ally]);
    assert!(!g.object_view(veteran).tapped);
    assert!(g.object_view(ally).tapped);
    reject(&mut g, target(veteran));
    reject(&mut g, target(foe));
    aim(&mut g, Target::Card(ally));
    settle(&mut g);
    assert!(!g.object_view(ally).tapped);
    assert!(g.object_view(ally).attacking);
    assert_eq!(stats(&g, ally), (5, 5));
    assert!(g.keywords(ally).contains(Keywords::INDESTRUCTIBLE));
    let surge = put(&mut g, p, "Triumphant Surge", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: surge });
    reject(&mut g, target(veteran));
    aim(&mut g, Target::Card(ally));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, STARTING_LIFE + 3);
    assert!(g.on_battlefield(ally));
    cleanup(&mut g);
    assert_eq!(stats(&g, ally), (3, 3));
    assert!(!g.keywords(ally).contains(Keywords::INDESTRUCTIBLE));
}

#[test]
fn surge_rechecks_power_while_shatter_draws_once_per_qualifying_player_then_destroys() {
    let p = Player::P0;
    let mut root = scenario(p);
    let bear = put(&mut root, p, "Bear Cub", Zone::Battlefield);
    let angel = put(&mut root, p.other(), "Serra Angel", Zone::Battlefield);
    let other = put(&mut root, p.other(), "Serra Angel", Zone::Battlefield);
    let mut surge = root.clone();
    let card = put(&mut surge, p, "Triumphant Surge", Zone::Hand);
    cast(&mut surge, card, Some(Target::Card(angel)));
    let mut invalid = surge.clone();
    invalid.add_counter(angel, CounterKind::MinusOne, 1);
    settle(&mut invalid);
    assert!(invalid.on_battlefield(angel));
    assert_eq!(invalid.state.players[p.index()].life, STARTING_LIFE);
    settle(&mut surge);
    assert_eq!(surge.object_view(angel).zone, Zone::Graveyard);
    assert_eq!(surge.state.players[p.index()].life, STARTING_LIFE + 3);

    put(&mut root, p, "Teferi's Ageless Insight", Zone::Battlefield);
    root.grant_keyword_effects(&[other], root.object_ref(other), Keywords::INDESTRUCTIBLE);
    for qualify in [false, true] {
        let mut g = root.clone();
        if qualify {
            g.add_counter(bear, CounterKind::PlusOne, 2);
        }
        play(&mut g, p, "Shatter the Sky");
        settle(&mut g);
        assert_eq!(
            g.state.players[p.index()].cards_drawn_this_turn,
            if qualify { 2 } else { 0 }
        );
        assert_eq!(g.state.players[p.other().index()].cards_drawn_this_turn, 1);
        assert!(g.on_battlefield(other));
        for id in [bear, angel] {
            assert_eq!(g.object_view(id).zone, Zone::Graveyard);
        }
    }
}

#[test]
fn alirios_sleeps_while_controlling_a_reflection_but_can_be_untapped_by_effects() {
    let p = Player::P0;
    let mut g = scenario(p);
    let source = play(&mut g, p, "Alirios, Enraptured");
    assert!(g.object_view(source).tapped);
    assert!(tokens(&g, p, 10347).is_empty());
    settle(&mut g);
    let group = tokens(&g, p, 10347);
    assert_eq!(group.len(), 1);
    let reflection = &group[0];
    assert_eq!(
        (reflection.power, reflection.toughness, reflection.colors),
        (3, 2, 2)
    );
    assert!(reflection.has_subtype("Reflection") && !reflection.tapped);
    assert!(!g.untap_active_player());
    assert!(g.object_view(source).tapped);
    let trick = put(&mut g, p, "Sudden Spinnerets", Zone::Hand);
    cast(&mut g, trick, Some(Target::Card(source)));
    settle(&mut g);
    assert!(!g.object_view(source).tapped);
    g.tap_objects(&[source]);
    g.change_controller(reflection.reference, p.other());
    assert!(!g.untap_active_player());
    assert!(!g.object_view(source).tapped);
}

#[test]
fn kraken_offers_one_payment_per_card_and_creates_tentacles_even_after_leaving() {
    let p = Player::P1;
    let mut g = scenario(p);
    let kraken = play(&mut g, p, "Nadir Kraken");
    let draw = put(&mut g, p, "Divination", Zone::Hand);
    cast(&mut g, draw, None);
    passes(&mut g);
    order(&mut g);
    assert_eq!(g.state.stack.len(), 2);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 2];
    let pay_one = Action::PayResolutionMana {
        payment: [0, 0, 0, 0, 0, 1],
    };
    passes(&mut g);
    reject(&mut g, Action::PayResolutionMana { payment: [0; 6] });
    let mut no = g.clone();
    branch(&mut no, Action::DeclineResolutionMana);
    assert_eq!(stats(&no, kraken), (2, 3));
    assert!(tokens(&no, p, 10348).is_empty());
    branch(&mut g, pay_one.clone());
    assert_eq!(stats(&g, kraken), (3, 4));
    assert_eq!(g.counter_count(kraken, CounterKind::PlusOne), 1);
    let mut moved = g.clone();
    moved.move_object(kraken, Zone::Hand);
    moved.move_object(kraken, Zone::Battlefield);
    passes(&mut moved);
    branch(&mut moved, pay_one.clone());
    assert_eq!(stats(&moved, kraken), (2, 3));
    assert_eq!(tokens(&moved, p, 10348).len(), 2);
    passes(&mut g);
    branch(&mut g, pay_one);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    assert_eq!(stats(&g, kraken), (4, 5));
    let tentacles = tokens(&g, p, 10348);
    assert_eq!(tentacles.len(), 2);
    for token in tentacles {
        assert!(token.has_subtype("Tentacle") && !token.tapped);
        assert_eq!((token.power, token.toughness, token.colors), (1, 1, 2));
    }
}
