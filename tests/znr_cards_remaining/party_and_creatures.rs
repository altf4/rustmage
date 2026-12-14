use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const WHITE: Mana = [1, 0, 0, 0, 0, 0];
const BLUE: Mana = [0, 1, 0, 0, 0, 0];
const GREEN: Mana = [0, 0, 0, 0, 1, 0];
const ROLES: [&str; 4] = ["Cleric", "Rogue", "Warrior", "Wizard"];

#[test]
fn springmantle_cleric_counts_actual_colors_only_when_cast() {
    let player = Player::P0;
    let mut game = scenario(player);
    let cleric = put(&mut game, player, "Springmantle Cleric", Zone::Hand);
    let payment = [2, 1, 0, 0, 1, 1];
    game.state.players[player.index()].mana = payment;
    act(&mut game, Action::AnnounceCast { card: cleric });
    act(&mut game, Action::PayCosts { payment });
    settle(&mut game);
    assert_eq!(game.object_view(cleric).counters.plus_one, 3);
    assert_eq!(stats(&game, cleric), (5, 6));

    let mut returned = scenario(player);
    let cleric = put(
        &mut returned,
        player,
        "Springmantle Cleric",
        Zone::Graveyard,
    );
    let zombify = put(&mut returned, player, "Zombify", Zone::Hand);
    cast(&mut returned, zombify, Some(Target::Card(cleric)));
    settle(&mut returned);
    assert_eq!(stats(&returned, cleric), (2, 3));
    assert_eq!(returned.object_view(cleric).counters.plus_one, 0);
}

#[test]
fn strength_of_solidarity_recounts_distinct_roles_after_a_response() {
    let player = Player::P0;
    let mut game = scenario(player);
    let recipient = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let foreign = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let cleric = put(
        &mut game,
        player,
        "Priest of Ancient Lore",
        Zone::Battlefield,
    );
    for _ in 0..2 {
        put(&mut game, player, "Brinebarrow Intruder", Zone::Battlefield);
    }
    put(&mut game, player, "Stonework Packbeast", Zone::Battlefield);
    let spell = put(&mut game, player, "Strength of Solidarity", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(foreign),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(recipient),
        },
    );
    pay(&mut game);
    game.move_object(cleric, Zone::Exile);
    settle(&mut game);
    assert_eq!(game.object_view(recipient).counters.plus_one, 2);
}

#[test]
fn party_discounts_leave_colored_costs_and_spell_outcomes_in_place() {
    let player = Player::P1;
    for (name, payment, too_little, expected) in [
        (
            "Veteran Adventurer",
            [0, 0, 0, 0, 1, 3],
            [0, 0, 0, 0, 0, 4],
            (5, 5),
        ),
        (
            "Sea Gate Colossus",
            [0, 0, 0, 0, 0, 5],
            [0, 0, 0, 0, 0, 4],
            (7, 5),
        ),
        (
            "Spoils of Adventure",
            [1, 1, 0, 0, 0, 2],
            [0, 1, 0, 0, 0, 3],
            (0, 0),
        ),
    ] {
        let mut game = scenario(player);
        let card = put(&mut game, player, name, Zone::Hand);
        let action = Action::AnnounceCast { card };
        put(&mut game, player, "Beskir Shieldmate", Zone::Battlefield);
        put(&mut game, player, "Stonework Packbeast", Zone::Battlefield);
        game.state.players[player.index()].mana = too_little;
        reject(&mut game, action.clone());
        game.state.players[player.index()].mana = payment;
        act(&mut game, action);
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].mana, [0; 6]);
        if name == "Spoils of Adventure" {
            assert_eq!(game.object_view(card).zone, Zone::Graveyard);
            assert_eq!(game.state.players[player.index()].life, 23);
            assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 3);
        } else {
            assert_eq!(game.object_view(card).zone, Zone::Battlefield);
            assert_eq!(stats(&game, card), expected);
            if name == "Veteran Adventurer" {
                let object = game.object_view(card);
                assert!(object.has_subtype("Human"));
                assert!(ROLES.iter().all(|role| object.has_subtype(role)));
                assert!(object.keywords.contains(Keywords::VIGILANCE));
            } else {
                assert_eq!(game.object_view(card).kinds, 17);
            }
        }
    }
}

#[test]
fn packbeast_roles_are_intrinsic_and_its_mana_conversion_needs_no_tap() {
    let player = Player::P0;
    let mut game = scenario(player);
    let beast = put(&mut game, player, "Stonework Packbeast", Zone::Hand);
    let hand = game.object_view(beast);
    assert!(hand.has_subtype("Beast") && ROLES.iter().all(|role| hand.has_subtype(role)));
    cast(&mut game, beast, None);
    settle(&mut game);
    assert_eq!(game.object_view(beast).kinds, 17);
    assert!(game.state.objects[beast as usize].summoning_sick);
    let convert = |payment, production| Action::ActivateMana {
        card: beast,
        ability: 0,
        payment,
        counter_payment: Counters::default(),
        production,
    };
    let one = [0, 0, 0, 0, 0, 1];
    let two = [0, 0, 0, 0, 0, 2];
    game.state.players[player.index()].mana = one;
    reject(&mut game, convert(one, WHITE));
    game.state.players[player.index()].mana = two;
    reject(&mut game, convert(two, one));
    for color in 0..5 {
        let mut branch = game.clone();
        let mut production = [0; 6];
        production[color] = 1;
        act(&mut branch, convert(two, production));
        assert_eq!(branch.state.players[player.index()].mana, production);
        assert!(!branch.object_view(beast).tapped);
    }
}

#[test]
fn the_tajuru_rogues_enter_with_distinct_combat_keywords() {
    let player = Player::P1;
    let mut game = scenario(player);
    for (name, body, keyword) in [
        ("Tajuru Blightblade", (1, 1), Keywords::DEATHTOUCH),
        ("Tajuru Snarecaster", (1, 4), Keywords::REACH),
    ] {
        let id = put(&mut game, player, name, Zone::Hand);
        cast(&mut game, id, None);
        settle(&mut game);
        let object = game.object_view(id);
        assert_eq!(object.zone, Zone::Battlefield);
        assert!(object.has_subtype("Elf") && object.has_subtype("Rogue"));
        assert_eq!(stats(&game, id), body);
        assert_eq!(object.keywords, keyword);
    }
}

#[test]
fn scythecat_counts_its_own_lands_and_ascetic_gains_three_on_entry() {
    let player = Player::P0;
    let mut game = scenario(player);
    let cat = put(&mut game, player, "Territorial Scythecat", Zone::Hand);
    let ascetic = put(&mut game, player, "Turntimber Ascetic", Zone::Hand);
    cast(&mut game, cat, None);
    settle(&mut game);
    assert!(game.object_view(cat).keywords.contains(Keywords::TRAMPLE));
    let own_land = put(&mut game, player, "Forest", Zone::Hand);
    let other_land = put(&mut game, player.other(), "Forest", Zone::Hand);
    act(&mut game, Action::PlayLand { card: own_land });
    settle(&mut game);
    assert_eq!(game.object_view(cat).counters.plus_one, 1);
    cast(&mut game, ascetic, None);
    settle(&mut game);
    assert_eq!(stats(&game, ascetic), (5, 4));
    assert_eq!(game.state.players[player.index()].life, 23);

    game.state.active = player.other();
    game.state.priority = player.other();
    game.state.land_played = false;
    act(&mut game, Action::PlayLand { card: other_land });
    settle(&mut game);
    assert_eq!(game.object_view(cat).counters.plus_one, 1);
}

#[test]
fn warleader_strengthens_only_other_controlled_warriors() {
    let player = Player::P0;
    let mut game = scenario(player);
    let ours = put(&mut game, player, "Beskir Shieldmate", Zone::Battlefield);
    let theirs = put(
        &mut game,
        player.other(),
        "Beskir Shieldmate",
        Zone::Battlefield,
    );
    let other_type = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let leader = put(&mut game, player, "Kargan Warleader", Zone::Hand);
    cast(&mut game, leader, None);
    settle(&mut game);
    assert_eq!(stats(&game, leader), (3, 3));
    assert_eq!(stats(&game, ours), (3, 2));
    assert_eq!(stats(&game, theirs), (2, 1));
    assert_eq!(stats(&game, other_type), (2, 2));
    game.move_object(leader, Zone::Graveyard);
    assert_eq!(stats(&game, ours), (2, 1));
}

#[test]
fn familiar_taps_for_either_color_and_observes_only_a_paid_kicker() {
    let player = Player::P1;
    let mut game = scenario(player);
    let familiar = put(&mut game, player, "Lullmage's Familiar", Zone::Battlefield);
    let tap = |production| Action::ActivateMana {
        card: familiar,
        ability: 0,
        payment: [0; 6],
        counter_payment: Counters::default(),
        production,
    };
    reject(&mut game, tap(WHITE));
    for production in [BLUE, GREEN] {
        let mut branch = game.clone();
        branch.state.players[player.index()].mana = [0; 6];
        act(&mut branch, tap(production));
        assert_eq!(branch.state.players[player.index()].mana, production);
        assert!(branch.object_view(familiar).tapped);
    }
    for kicked in [false, true] {
        let card = put(&mut game, player, "Viashino Branchrider", Zone::Hand);
        act(&mut game, Action::AnnounceCast { card });
        act(&mut game, Action::ChooseKicker { pay: kicked });
        pay(&mut game);
        settle(&mut game);
        assert_eq!(
            game.state.players[player.index()].life,
            20 + if kicked { 2 } else { 0 }
        );
    }
}
