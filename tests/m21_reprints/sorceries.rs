use super::{finish_targets, pass_pair};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

#[test]
fn crash_through_draws_one_and_grants_trample_only_to_its_resolution_cohort() {
    let player = Player::P0;
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Crash Through", Zone::Hand);
    let own = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let opposing = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let later = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    let top = put(&mut game, player, "Forest", Zone::Library);
    cast(&mut game, spell, None);
    settle(&mut game);
    assert_eq!(game.object_view(top).zone, Zone::Hand);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    assert!(game.object_view(own).keywords.contains(Keywords::TRAMPLE));
    assert!(
        !game
            .object_view(opposing)
            .keywords
            .contains(Keywords::TRAMPLE)
    );
    cast(&mut game, later, None);
    settle(&mut game);
    assert!(!game.object_view(later).keywords.contains(Keywords::TRAMPLE));
    game.begin_step(Step::End);
    pass_pair(&mut game);
    assert!(!game.object_view(own).keywords.contains(Keywords::TRAMPLE));
}

#[test]
fn sanguine_indulgence_counts_gross_life_gained_and_returns_zero_one_or_two_own_creature_cards() {
    let player = Player::P0;
    let opponent = player.other();
    for (discount, selection) in [(false, 0), (true, 1), (true, 2)] {
        let mut game = scenario(player);
        let source = put(
            &mut game,
            player,
            if discount {
                "Revitalize"
            } else {
                "Mesa Cavalier"
            },
            Zone::Hand,
        );
        cast(&mut game, source, None);
        settle(&mut game);
        assert_eq!(
            game.state.players[player.index()].life,
            if discount { 23 } else { 22 }
        );
        if discount {
            let shock = put(&mut game, opponent, "Shock", Zone::Hand);
            act(&mut game, Action::Pass);
            cast(&mut game, shock, Some(Target::Player(player)));
            settle(&mut game);
            assert_eq!(game.state.players[player.index()].life, 21);
        }
        let indulgence = put(&mut game, player, "Sanguine Indulgence", Zone::Hand);
        let creatures = ["Grizzly Bears", "Hill Giant"]
            .map(|name| put(&mut game, player, name, Zone::Graveyard));
        let foreign = put(&mut game, opponent, "Grizzly Bears", Zone::Graveyard);
        let land = put(&mut game, player, "Forest", Zone::Graveyard);
        let announce = Action::AnnounceCast { card: indulgence };
        game.state.players[player.index()].mana = [0, 0, 1, 0, 0, 0];
        if !discount {
            reject(&mut game, announce.clone());
            game.state.players[player.index()].mana[5] = 3;
        }
        act(&mut game, announce);
        for card in [foreign, land] {
            reject(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(card),
                },
            );
        }
        for &card in &creatures[..selection] {
            act(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(card),
                },
            );
        }
        finish_targets(&mut game);
        pay(&mut game);
        assert_eq!(game.state.players[player.index()].mana, [0; 6]);
        settle(&mut game);
        for (index, card) in creatures.into_iter().enumerate() {
            assert_eq!(
                game.object_view(card).zone,
                if index < selection {
                    Zone::Hand
                } else {
                    Zone::Graveyard
                }
            );
        }
    }
}

#[test]
fn primal_might_pumps_before_fighting_and_its_second_target_is_optional() {
    let player = Player::P0;
    for (x, fight) in [(0, false), (2, false), (2, true)] {
        let mut game = scenario(player);
        let own = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let enemy = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
        let spell = put(&mut game, player, "Primal Might", Zone::Hand);
        game.state.players[player.index()].mana = [0, 0, 0, 0, 1, x];
        act(&mut game, Action::AnnounceCast { card: spell });
        act(&mut game, Action::ChooseX { value: x });
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(enemy),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(own),
            },
        );
        if fight {
            reject(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(own),
                },
            );
            act(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(enemy),
                },
            );
        }
        finish_targets(&mut game);
        pay(&mut game);
        assert_eq!(game.state.players[player.index()].mana, [0; 6]);

        if fight {
            let mut absent = game.clone();
            absent.move_object(own, Zone::Exile);
            settle(&mut absent);
            assert_eq!(absent.object_view(enemy).zone, Zone::Battlefield);
            assert_eq!(absent.object_view(enemy).damage, 0);
        }
        settle(&mut game);
        let power = 2 + i128::from(x);
        assert_eq!(stats(&game, own), (power, power));
        assert_eq!(game.object_view(own).damage, if fight { 3 } else { 0 });
        assert_eq!(
            game.object_view(enemy).zone,
            if fight {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
    }
}
