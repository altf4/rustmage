use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn spell(game: &mut Game, player: Player, name: &str, target: Option<Target>) -> CardId {
    let card = put(game, player, name, Zone::Hand);
    cast(game, card, target);
    card
}

#[test]
fn sure_strike_can_make_vanquish_the_weaks_only_target_illegal() {
    let mut game = scenario(P);
    let creature = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let too_strong = put(&mut game, Q, "Colossal Dreadmaw", Zone::Battlefield);
    let vanquish = put(&mut game, P, "Vanquish the Weak", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: vanquish });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(too_strong),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(creature),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay(&mut game);

    let mut unchanged = game.clone();
    settle(&mut unchanged);
    assert_eq!(unchanged.object_view(creature).zone, Zone::Graveyard);

    act(&mut game, Action::Pass);
    spell(&mut game, Q, "Sure Strike", Some(Target::Card(creature)));
    settle(&mut game);
    assert_eq!(stats(&game, creature), (5, 2));
    assert!(game.keywords(creature).contains(Keywords::FIRST_STRIKE));
    assert_eq!(game.object_view(creature).zone, Zone::Battlefield);
}

#[test]
fn hoarder_leaves_treasure_after_death_and_unfriendly_fire_deals_four() {
    let mut game = scenario(P);
    let hoarder = spell(&mut game, P, "Dire Fleet Hoarder", None);
    settle(&mut game);
    assert_eq!(game.controlled_token_ids(P).count(), 0);
    spell(&mut game, P, "Unfriendly Fire", Some(Target::Card(hoarder)));
    settle(&mut game);
    let treasure = game.controlled_token_ids(P).next().unwrap();
    assert_eq!(
        game.object_view(treasure).card,
        Card::from_catalogue_id(5302)
    );
    assert_eq!(game.object_view(hoarder).zone, Zone::Graveyard);
    spell(&mut game, P, "Unfriendly Fire", Some(Target::Player(Q)));
    settle(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 16);
}

#[test]
fn seekers_squire_explores_and_heartstopper_can_buy_deathtouch() {
    let mut game = scenario(P);
    let land = put(&mut game, P, "Mountain", Zone::Library);
    let squire = spell(&mut game, P, "Seekers' Squire", None);
    settle(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Hand);
    assert_eq!(stats(&game, squire), (1, 2));
    let heartstopper = spell(&mut game, P, "Skittering Heartstopper", None);
    settle(&mut game);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: heartstopper,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    assert!(game.keywords(heartstopper).contains(Keywords::DEATHTOUCH));
}

#[test]
fn storm_fleet_pyromancer_only_hits_a_target_after_raid() {
    for raid in [false, true] {
        let mut game = scenario(P);
        if raid {
            let attacker = put(&mut game, P, "Bear Cub", Zone::Battlefield);
            game.begin_step(Step::BeginCombat);
            game.give_priority();
            act(&mut game, Action::Pass);
            act(&mut game, Action::Pass);
            act(&mut game, Action::Attack { card: attacker });
            act(&mut game, Action::FinishAttackers);
            game.begin_step(Step::Main2);
            game.give_priority();
            game.state.players[P.index()].mana[3] = 5;
        }
        spell(&mut game, P, "Storm Fleet Pyromancer", None);
        if raid {
            act(&mut game, Action::Pass);
            act(&mut game, Action::Pass);
            act(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Player(Q),
                },
            );
            if game.legal_actions().contains(&Action::FinishTargets) {
                act(&mut game, Action::FinishTargets);
            }
        }
        settle(&mut game);
        assert_eq!(
            game.state.players[Q.index()].life,
            if raid { 18 } else { 20 }
        );
    }
}
