//! Actual Core Set 2019 land play, funding and cleanup scenarios.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn mana_ability_for(game: &Game, land: CardId, expected: [u32; 6]) -> Option<Action> {
    game.legal_actions().into_iter().find(|action| {
        matches!(action, Action::ActivateMana { card, production, .. }
            if *card == land && *production == expected)
    })
}

#[test]
fn dual_lands_enter_tapped_and_produce_exactly_one_of_their_colors() {
    let player = Player::P0;
    for (name, colors) in [
        ("Cinder Barrens", [2, 3]),
        ("Forsaken Sanctuary", [0, 2]),
        ("Foul Orchard", [2, 4]),
        ("Highland Lake", [1, 3]),
        ("Meandering River", [0, 1]),
        ("Stone Quarry", [3, 0]),
        ("Submerged Boneyard", [1, 2]),
        ("Timber Gorge", [3, 4]),
        ("Tranquil Expanse", [4, 0]),
        ("Woodland Stream", [4, 1]),
    ] {
        let mut game = scenario(player);
        let land = put(&mut game, player, name, Zone::Hand);
        game.state.players[player.index()].mana = [0; 6];
        act(&mut game, Action::PlayLand { card: land });
        assert!(game.object_view(land).tapped, "{name}");
        assert!(!game.object_view(land).has_subtype("Gate"));
        for color in 0..6 {
            let mut mana = [0; 6];
            mana[color] = 1;
            assert!(mana_ability_for(&game, land, mana).is_none(), "{name}");
        }
        game.untap_objects(&[land], untap_rules::UntapCause::Effect);
        for color in 0..6 {
            let mut mana = [0; 6];
            mana[color] = 1;
            if colors.contains(&color) {
                let mut branch = game.clone();
                act(&mut branch, mana_ability_for(&game, land, mana).unwrap());
                assert_eq!(branch.state.players[player.index()].mana, mana, "{name}");
                assert!(branch.object_view(land).tapped);
            } else {
                assert!(mana_ability_for(&game, land, mana).is_none(), "{name}");
            }
        }
    }
}

#[test]
fn rupture_spire_enters_tapped_then_uses_the_stack_for_its_payment() {
    let player = Player::P0;
    let mut game = scenario(player);
    game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 1];
    let spire = put(&mut game, player, "Rupture Spire", Zone::Hand);
    act(&mut game, Action::PlayLand { card: spire });
    assert!(game.object_view(spire).tapped);
    assert_eq!(game.state.stack.len(), 1);
    pass_pair(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::DeclineResolutionMana);
    settle(&mut decline);
    assert_eq!(decline.object_view(spire).zone, Zone::Graveyard);

    act(
        &mut game,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 1],
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(spire).zone, Zone::Battlefield);
    assert!(game.object_view(spire).tapped);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    game.untap_objects(&[spire], untap_rules::UntapCause::Effect);
    for color in 0..5 {
        let mut mana = [0; 6];
        mana[color] = 1;
        let mut branch = game.clone();
        act(&mut branch, mana_ability_for(&game, spire, mana).unwrap());
        assert_eq!(branch.state.players[player.index()].mana, mana);
    }
}

#[test]
fn reliquary_tower_preserves_the_large_hand_through_cleanup() {
    let player = Player::P0;
    let mut game = scenario(player);
    let tower = put(&mut game, player, "Reliquary Tower", Zone::Hand);
    act(&mut game, Action::PlayLand { card: tower });
    for _ in 0..9 {
        put(&mut game, player, "Forest", Zone::Hand);
    }
    assert_eq!(game.maximum_hand_size(player), None);
    assert_eq!(game.maximum_hand_size(player.other()), Some(7));
    game.state.players[player.index()].mana = [0; 6];
    let colorless = [0, 0, 0, 0, 0, 1];
    let mana = mana_ability_for(&game, tower, colorless).unwrap();
    act(&mut game, mana);
    assert_eq!(game.state.players[player.index()].mana, colorless);

    let mut absent = game.clone();
    absent.move_object(tower, Zone::Graveyard);
    absent.begin_step(Step::End);
    absent.give_priority();
    pass_pair(&mut absent);
    assert_eq!(absent.state.pending, Pending::Discard);
    game.begin_step(Step::End);
    game.give_priority();
    pass_pair(&mut game);
    assert_ne!(game.state.pending, Pending::Discard);
    assert_eq!(game.hand_count(player), 9);
}

#[test]
fn detection_tower_pays_separately_for_its_player_and_creature_hexproof_bypass() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let tower = put(&mut game, player, "Detection Tower", Zone::Hand);
    act(&mut game, Action::PlayLand { card: tower });
    let creature = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    let artifact = put(&mut game, opponent, "Witching Well", Zone::Battlefield);
    put(&mut game, player, "Witching Well", Zone::Battlefield);
    let shield = put(&mut game, opponent, "Lazotep Plating", Zone::Hand);
    game.state.priority = opponent;
    cast(&mut game, shield, None);
    settle(&mut game);

    let shock = put(&mut game, player, "Shock", Zone::Hand);
    let disenchant = put(&mut game, player, "Disenchant", Zone::Hand);
    let mut absent = game.clone();
    act(&mut absent, Action::AnnounceCast { card: shock });
    reject(
        &mut absent,
        Action::ChooseTarget {
            target: Target::Card(creature),
        },
    );
    reject(
        &mut absent,
        Action::ChooseTarget {
            target: Target::Player(opponent),
        },
    );

    let mut producer = game.clone();
    producer.state.players[player.index()].mana = [0; 6];
    let colorless = [0, 0, 0, 0, 0, 1];
    let mana = mana_ability_for(&producer, tower, colorless).unwrap();
    act(&mut producer, mana);
    assert_eq!(producer.state.players[player.index()].mana, colorless);
    assert!(producer.object_view(tower).tapped);

    act(
        &mut game,
        Action::AnnounceActivate {
            card: tower,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    pay(&mut game);
    settle(&mut game);
    game.move_object(tower, Zone::Graveyard);
    let mut player_target = game.clone();
    cast(&mut player_target, shock, Some(Target::Player(opponent)));
    settle(&mut player_target);
    assert_eq!(player_target.state.players[opponent.index()].life, 18);
    let mut artifact_target = game.clone();
    act(
        &mut artifact_target,
        Action::AnnounceCast { card: disenchant },
    );
    reject(
        &mut artifact_target,
        Action::ChooseTarget {
            target: Target::Card(artifact),
        },
    );
    cast(&mut game, shock, Some(Target::Card(creature)));
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
}
