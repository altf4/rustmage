use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn resolve_top(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn each_equipment_attaches_on_entry_and_uses_its_printed_equip_cost() {
    let player = Player::P0;
    for (name, equip, bonus, warrior_bonus, flying) in [
        ("Cliffhaven Kitesail", 2, (0, 0), (0, 0), true),
        ("Relic Axe", 2, (1, 1), (2, 1), false),
        ("Utility Knife", 3, (1, 1), (1, 1), false),
    ] {
        let mut game = scenario(player);
        let bear = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let warrior = put(&mut game, player, "Beskir Shieldmate", Zone::Battlefield);
        let foreign = put(
            &mut game,
            player.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        );
        let equipment = put(&mut game, player, name, Zone::Hand);
        cast(&mut game, equipment, None);
        resolve_top(&mut game);
        reject(&mut game, target(foreign));
        act(&mut game, target(bear));
        settle(&mut game);
        assert_eq!(stats(&game, bear), (2 + bonus.0, 2 + bonus.1));
        assert_eq!(
            game.object_view(bear).keywords.contains(Keywords::FLYING),
            flying
        );

        game.state.players[player.index()].mana = [0, 0, 0, 0, 0, equip - 1];
        reject(&mut game, activate(equipment, 0));
        game.state.players[player.index()].mana = [0, 0, 0, 0, 0, equip];
        act(&mut game, activate(equipment, 0));
        reject(&mut game, target(foreign));
        act(&mut game, target(warrior));
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].mana, [0; 6]);
        assert_eq!(stats(&game, bear), (2, 2));
        assert_eq!(
            stats(&game, warrior),
            (2 + warrior_bonus.0, 1 + warrior_bonus.1)
        );
        assert_eq!(
            game.object_view(warrior)
                .keywords
                .contains(Keywords::FLYING),
            flying
        );
    }
}

#[test]
fn supplies_enters_tapped_draws_and_pays_a_real_sacrifice_for_the_second_draw() {
    let player = Player::P1;
    let mut game = scenario(player);
    let artifact = put(&mut game, player, "Spare Supplies", Zone::Hand);
    cast(&mut game, artifact, None);
    settle(&mut game);
    assert!(game.object_view(artifact).tapped);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    reject(&mut game, activate(artifact, 0));
    game.state.objects[artifact as usize].tapped = false;
    game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 2];
    act(&mut game, activate(artifact, 0));
    pay(&mut game);
    assert_eq!(game.object_view(artifact).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 2);
}

#[test]
fn rootgrazer_privately_deploys_or_returns_only_a_basic_land() {
    let player = Player::P0;
    let mut game = scenario(player);
    let grazer = put(&mut game, player, "Murasa Rootgrazer", Zone::Battlefield);
    assert!(
        game.object_view(grazer)
            .keywords
            .contains(Keywords::VIGILANCE)
    );
    let land = put(&mut game, player, "Plains", Zone::Hand);
    let nonbasic = put(&mut game, player, "Evolving Wilds", Zone::Hand);
    let opposing_land = put(&mut game, player.other(), "Forest", Zone::Battlefield);
    let choose = |game: &Game, id| Action::ChooseHandCard {
        object: Some(game.object_ref(id)),
    };

    act(&mut game, activate(grazer, 0));
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    assert!(game.object_view(grazer).tapped);
    resolve_top(&mut game);
    assert!(matches!(game.state.pending, Pending::HandCardChoice { player: p } if p == player));
    let invalid = choose(&game, nonbasic);
    reject(&mut game, invalid);
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseHandCard { object: None });
    assert_eq!(decline.object_view(land).zone, Zone::Hand);
    let land_choice = choose(&game, land);
    act(&mut game, land_choice);
    if game
        .legal_actions()
        .contains(&Action::ChooseHandCard { object: None })
    {
        act(&mut game, Action::ChooseHandCard { object: None });
    }
    assert_eq!(game.object_view(land).zone, Zone::Battlefield);
    assert_eq!(game.object_view(nonbasic).zone, Zone::Hand);

    game.state.objects[grazer as usize].tapped = false;
    act(&mut game, activate(grazer, 1));
    reject(&mut game, target(opposing_land));
    act(&mut game, target(land));
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Hand);
    assert!(game.object_view(grazer).tapped);
}

#[test]
fn brushfire_elemental_attacks_immediately_and_a_power_two_creature_cannot_block() {
    let player = Player::P1;
    let mut game = scenario(player);
    let elemental = put(&mut game, player, "Brushfire Elemental", Zone::Hand);
    let small = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let large = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    cast(&mut game, elemental, None);
    settle(&mut game);
    let land = put(&mut game, player, "Mountain", Zone::Hand);
    act(&mut game, Action::PlayLand { card: land });
    settle(&mut game);
    assert_eq!(stats(&game, elemental), (3, 3));
    for _ in 0..16 {
        if game.state.pending == Pending::Attackers {
            break;
        }
        act(&mut game, Action::Pass);
    }
    act(&mut game, Action::Attack { card: elemental });
    act(&mut game, Action::FinishAttackers);
    for _ in 0..16 {
        if game.state.pending == Pending::Blockers {
            break;
        }
        act(&mut game, Action::Pass);
    }
    reject(
        &mut game,
        Action::Block {
            blocker: small,
            attacker: elemental,
        },
    );
    act(
        &mut game,
        Action::Block {
            blocker: large,
            attacker: elemental,
        },
    );
}

#[test]
fn cleric_of_lifes_bond_counts_another_cleric_and_only_the_first_gain_each_turn() {
    let player = Player::P0;
    let mut game = scenario(player);
    let cleric = put(&mut game, player, "Cleric of Life's Bond", Zone::Hand);
    cast(&mut game, cleric, None);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 20);
    for (life, counters) in [(21, 1), (22, 1)] {
        let another = put(&mut game, player, "Mistwalker", Zone::Hand);
        cast(&mut game, another, None);
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].life, life);
        assert_eq!(game.object_view(cleric).counters.plus_one, counters);
    }

    game.begin_turn();
    game.give_priority();
    if game.actor() == Some(player.other()) {
        act(&mut game, Action::Pass);
    }
    game.state.players[player.index()].mana = [3, 0, 0, 0, 0, 0];
    let instant = put(&mut game, player, "Revitalize", Zone::Hand);
    cast(&mut game, instant, None);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 25);
    assert_eq!(game.object_view(cleric).counters.plus_one, 2);
}

#[test]
fn phylath_counts_basic_lands_and_places_counters_on_one_controlled_plant() {
    let player = Player::P0;
    let mut game = scenario(player);
    for land in ["Forest", "Mountain", "Evolving Wilds"] {
        put(&mut game, player, land, Zone::Battlefield);
    }
    put(&mut game, player.other(), "Forest", Zone::Battlefield);
    let foreign_plant = put(&mut game, player.other(), "Mistwalker", Zone::Battlefield);
    let phylath = put(&mut game, player, "Phylath, World Sculptor", Zone::Hand);
    cast(&mut game, phylath, None);
    settle(&mut game);
    let plants: Vec<_> = game.controlled_token_ids(player).collect();
    assert_eq!(plants.len(), 2);
    assert!(
        plants
            .iter()
            .all(|&id| { game.object_view(id).has_subtype("Plant") && stats(&game, id) == (0, 1) })
    );

    let land = put(&mut game, player, "Evolving Wilds", Zone::Hand);
    act(&mut game, Action::PlayLand { card: land });
    reject(&mut game, target(foreign_plant));
    reject(&mut game, target(phylath));
    act(&mut game, target(plants[1]));
    settle(&mut game);
    assert_eq!(game.object_view(plants[0]).counters.plus_one, 0);
    assert_eq!(game.object_view(plants[1]).counters.plus_one, 4);
}

#[test]
fn mystic_triggers_on_an_instant_a_sorcery_or_a_wizard() {
    let player = Player::P1;
    let mut game = scenario(player);
    let mystic = put(&mut game, player, "Umara Mystic", Zone::Battlefield);
    assert!(game.object_view(mystic).keywords.contains(Keywords::FLYING));
    for (name, target_player, power) in [
        ("Shock", Some(player.other()), 3),
        ("Divination", None, 5),
        ("Mistwalker", None, 7),
        ("Grizzly Bears", None, 7),
    ] {
        let spell = put(&mut game, player, name, Zone::Hand);
        cast(&mut game, spell, target_player.map(Target::Player));
        settle(&mut game);
        assert_eq!(stats(&game, mystic), (power, 3));
    }
    game.finish_cleanup();
    assert_eq!(stats(&game, mystic), (1, 3));
}
