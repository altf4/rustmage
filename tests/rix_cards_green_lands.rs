//! Played Rivals green card spells, tokens and broad board effects.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const PLAYER: Player = Player::P0;

#[test]
fn aggressive_urge_pumps_and_draws_if_its_target_stays_legal() {
    let mut game = scenario(PLAYER);
    let creature = put(&mut game, PLAYER, "Bear Cub", Zone::Battlefield);
    let urge = put(&mut game, PLAYER, "Aggressive Urge", Zone::Hand);
    let draw = put(&mut game, PLAYER, "Forest", Zone::Library);
    let murder = put(&mut game, PLAYER.other(), "Murder", Zone::Hand);
    cast(&mut game, urge, Some(Target::Card(creature)));

    let mut interrupted = game.clone();
    act(&mut interrupted, Action::Pass);
    cast(&mut interrupted, murder, Some(Target::Card(creature)));
    settle(&mut interrupted);
    assert_eq!(interrupted.object_view(creature).zone, Zone::Graveyard);
    assert_eq!(interrupted.object_view(draw).zone, Zone::Library);

    settle(&mut game);
    assert_eq!(stats(&game, creature), (3, 3));
    assert_eq!(game.object_view(draw).zone, Zone::Hand);
    game.begin_step(Step::Cleanup);
    game.finish_cleanup();
    assert_eq!(stats(&game, creature), (2, 2));
}

#[test]
fn crested_herdcaller_makes_another_green_three_three_trampler() {
    let mut game = scenario(PLAYER);
    let herdcaller = put(&mut game, PLAYER, "Crested Herdcaller", Zone::Hand);
    cast(&mut game, herdcaller, None);
    settle(&mut game);
    assert_eq!(stats(&game, herdcaller), (3, 3));
    assert!(game.keywords(herdcaller).contains(Keywords::TRAMPLE));
    let dinosaurs: Vec<_> = game
        .observe(PLAYER)
        .objects
        .iter()
        .filter(|object| object.is_token() && object.has_subtype("Dinosaur"))
        .map(|object| object.id)
        .collect();
    let [token] = dinosaurs.as_slice() else {
        panic!("expected one Dinosaur token")
    };
    let dinosaur = game.object_view(*token);
    assert_eq!(dinosaur.card, Card::from_catalogue_id(12307));
    assert_eq!(dinosaur.controller, PLAYER);
    assert_eq!(dinosaur.colors, 1 << 4);
    assert_eq!(stats(&game, *token), (3, 3));
    assert!(game.keywords(*token).contains(Keywords::TRAMPLE));
}

#[test]
fn stampede_knights_remove_only_generic_mana_from_dinosaurs() {
    let mut game = scenario(PLAYER);
    let first = put(&mut game, PLAYER, "Knight of the Stampede", Zone::Hand);
    let second = put(&mut game, PLAYER, "Knight of the Stampede", Zone::Hand);
    let dinosaur = put(&mut game, PLAYER, "Colossal Dreadmaw", Zone::Hand);
    let ordinary = put(&mut game, PLAYER, "Garruk's Uprising", Zone::Hand);
    cast(&mut game, first, None);
    settle(&mut game);
    cast(&mut game, second, None);
    settle(&mut game);
    game.state.players[PLAYER.index()].mana = [0, 0, 0, 0, 1, 1];
    reject(&mut game, Action::AnnounceCast { card: dinosaur });
    game.state.players[PLAYER.index()].mana = [0, 0, 0, 0, 2, 0];
    reject(&mut game, Action::AnnounceCast { card: ordinary });
    cast(&mut game, dinosaur, None);
    settle(&mut game);
    assert_eq!(stats(&game, dinosaur), (6, 6));
    assert!(game.keywords(dinosaur).contains(Keywords::TRAMPLE));
    assert_eq!(game.state.players[PLAYER.index()].mana, [0; 6]);
}

#[test]
fn orazca_frillback_is_a_four_two_dinosaur_without_abilities() {
    let mut game = scenario(PLAYER);
    let dinosaur = put(&mut game, PLAYER, "Orazca Frillback", Zone::Hand);
    cast(&mut game, dinosaur, None);
    settle(&mut game);
    let object = game.object_view(dinosaur);
    assert_eq!(object.zone, Zone::Battlefield);
    assert!(object.has_subtype("Dinosaur"));
    assert_eq!(stats(&game, dinosaur), (4, 2));
    assert_eq!(game.keywords(dinosaur), Keywords::NONE);
    assert!(!object.card.has_rules_abilities());
}

#[test]
fn strength_of_the_pack_adds_two_counters_to_each_controlled_creature() {
    let mut game = scenario(PLAYER);
    let ally = put(&mut game, PLAYER, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, PLAYER.other(), "Bear Cub", Zone::Battlefield);
    let land = put(&mut game, PLAYER, "Forest", Zone::Battlefield);
    let caller = put(&mut game, PLAYER, "Crested Herdcaller", Zone::Hand);
    let strength = put(&mut game, PLAYER, "Strength of the Pack", Zone::Hand);
    cast(&mut game, caller, None);
    settle(&mut game);
    let token = game
        .observe(PLAYER)
        .objects
        .iter()
        .find(|object| object.is_token() && object.has_subtype("Dinosaur"))
        .unwrap()
        .id;
    cast(&mut game, strength, None);
    settle(&mut game);
    for creature in [ally, caller, token] {
        assert_eq!(game.counter_count(creature, CounterKind::PlusOne), 2);
    }
    for object in [enemy, land] {
        assert_eq!(game.counter_count(object, CounterKind::PlusOne), 0);
    }
}

#[test]
fn enter_the_unknown_explores_before_granting_an_additional_land() {
    let mut game = scenario(PLAYER);
    let explorer = put(&mut game, PLAYER, "Bear Cub", Zone::Battlefield);
    let first_land = put(&mut game, PLAYER, "Forest", Zone::Hand);
    let extra_land = put(&mut game, PLAYER, "Island", Zone::Library);
    let spell = put(&mut game, PLAYER, "Enter the Unknown", Zone::Hand);
    let murder = put(&mut game, PLAYER.other(), "Murder", Zone::Hand);
    act(&mut game, Action::PlayLand { card: first_land });
    cast(&mut game, spell, Some(Target::Card(explorer)));

    let mut interrupted = game.clone();
    act(&mut interrupted, Action::Pass);
    cast(&mut interrupted, murder, Some(Target::Card(explorer)));
    settle(&mut interrupted);
    assert_eq!(interrupted.object_view(extra_land).zone, Zone::Library);
    let extra = put(&mut interrupted, PLAYER, "Island", Zone::Hand);
    reject(&mut interrupted, Action::PlayLand { card: extra });

    settle(&mut game);
    assert_eq!(game.object_view(extra_land).zone, Zone::Hand);
    act(&mut game, Action::PlayLand { card: extra_land });
    assert_eq!(game.object_view(extra_land).zone, Zone::Battlefield);
    let third = put(&mut game, PLAYER, "Forest", Zone::Hand);
    reject(&mut game, Action::PlayLand { card: third });
}
