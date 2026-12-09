//! March of the Machine scenarios for collector numbers 73 through 145.

mod support;

use rustmage as _;
use rustmage_core::{cards::*, engine::*};
use support::*;

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn target(game: &mut Game, card: CardId) {
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(card),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

#[test]
fn preening_champion_enters_as_a_flying_knight_and_creates_the_blue_red_elemental() {
    let player = Player::P0;
    let mut game = scenario(player);
    let champion = put(&mut game, player, "Preening Champion", Zone::Hand);
    cast(&mut game, champion, None);
    settle(&mut game);
    assert_eq!(stats(&game, champion), (2, 2));
    assert!(game.keywords(champion).contains(Keywords::FLYING));
    assert!(game.has_subtype(champion, "Knight"));

    let elemental: Vec<_> = game
        .observe(player)
        .objects
        .into_iter()
        .filter(|object| object.zone == Zone::Battlefield && object.is_token())
        .collect();
    assert_eq!(elemental.len(), 1);
    assert_eq!(elemental[0].controller, player);
    assert_eq!((elemental[0].power, elemental[0].toughness), (1, 1));
    assert_eq!(elemental[0].colors, 2 | 8);
    assert!(elemental[0].has_subtype("Elemental"));
}

#[test]
fn protocol_knight_checks_for_another_knight_after_you_choose_an_opposing_creature() {
    let player = Player::P1;
    let mut game = scenario(player);
    let knight = put(&mut game, player, "Protocol Knight", Zone::Hand);
    let other = put(&mut game, player, "Knight of Malice", Zone::Battlefield);
    let victim = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    cast(&mut game, knight, None);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(knight),
        },
    );
    target(&mut game, victim);
    let mut alone = game.clone();
    alone.move_object(other, Zone::Graveyard);
    settle(&mut alone);
    assert!(alone.object_view(victim).tapped);
    assert_eq!(alone.counter_count(victim, CounterKind::Stun), 0);

    settle(&mut game);
    assert_eq!(stats(&game, knight), (3, 4));
    assert!(game.object_view(victim).tapped);
    assert_eq!(game.counter_count(victim, CounterKind::Stun), 1);
}

#[test]
fn saiba_cryptomancer_can_flash_in_and_grants_only_hexproof_from_backup() {
    let player = Player::P0;
    let mut game = scenario(player);
    game.state.active = player.other();
    let cryptomancer = put(&mut game, player, "Saiba Cryptomancer", Zone::Hand);
    let ally = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    cast(&mut game, cryptomancer, None);
    pass_pair(&mut game);
    let mut itself = game.clone();
    target(&mut itself, cryptomancer);
    settle(&mut itself);
    assert_eq!(stats(&itself, cryptomancer), (1, 2));
    assert_eq!(itself.counter_count(ally, CounterKind::PlusOne), 0);

    target(&mut game, ally);
    settle(&mut game);
    assert_eq!(stats(&game, cryptomancer), (0, 1));
    assert_eq!(stats(&game, ally), (3, 3));
    assert!(
        game.keywords(cryptomancer)
            .contains(Keywords::FLASH.union(Keywords::HEXPROOF))
    );
    assert!(game.keywords(ally).contains(Keywords::HEXPROOF));
    assert!(!game.keywords(ally).contains(Keywords::FLASH));
    game.finish_cleanup();
    assert!(!game.keywords(ally).contains(Keywords::HEXPROOF));
    assert_eq!(game.counter_count(ally, CounterKind::PlusOne), 1);
}

#[test]
fn thunderhead_squadron_and_transcendent_message_convoke_a_blue_creature() {
    use rustmage_core::engine::convoke::ConvokeContribution;

    let player = Player::P1;
    for (name, x) in [
        ("Thunderhead Squadron", None),
        ("Transcendent Message", Some(2)),
    ] {
        let mut game = scenario(player);
        let convoker = put(&mut game, player, "Spectral Sailor", Zone::Battlefield);
        let spell = put(&mut game, player, name, Zone::Hand);
        game.state.players[player.index()].mana = if x.is_some() {
            [0, 3, 0, 0, 0, 2]
        } else {
            [0, 0, 0, 0, 0, 5]
        };
        act(&mut game, Action::AnnounceCast { card: spell });
        if let Some(value) = x {
            act(&mut game, Action::ChooseX { value });
        }
        act(&mut game, Action::BeginConvoke);
        let object = game.object_ref(convoker);
        reject(
            &mut game,
            Action::ChooseConvoker {
                object,
                contribution: ConvokeContribution::Red,
            },
        );
        act(
            &mut game,
            Action::ChooseConvoker {
                object,
                contribution: ConvokeContribution::Blue,
            },
        );
        assert!(!game.object_view(convoker).tapped);
        pay(&mut game);
        assert!(game.object_view(convoker).tapped);

        settle(&mut game);
        if let Some(amount) = x {
            assert_eq!(
                game.state.players[player.index()].cards_drawn_this_turn,
                u64::from(amount)
            );
            assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
        } else {
            assert_eq!(stats(&game, spell), (3, 4));
            assert!(game.keywords(spell).contains(Keywords::FLYING));
        }
    }
}

#[test]
fn zhalfirin_shapecraft_changes_base_stats_then_draws_only_if_its_target_is_legal() {
    let player = Player::P0;
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Zhalfirin Shapecraft", Zone::Hand);
    let victim = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    game.add_counter(victim, CounterKind::PlusOne, 1);
    cast(&mut game, spell, Some(Target::Card(victim)));
    let mut blinked = game.clone();
    blinked.move_object(victim, Zone::Exile);
    blinked.move_object(victim, Zone::Battlefield);
    settle(&mut blinked);
    assert_eq!(stats(&blinked, victim), (2, 2));
    assert_eq!(
        blinked.state.players[player.index()].cards_drawn_this_turn,
        0
    );

    settle(&mut game);
    assert_eq!(stats(&game, victim), (5, 4));
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    game.finish_cleanup();
    assert_eq!(stats(&game, victim), (3, 3));
}
