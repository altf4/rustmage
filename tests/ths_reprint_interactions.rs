//! Runtime coverage for existing reprints previously checked by rule equality.
use crate::{
    flows::{advance, choose_targets},
    forks::{aim, branch},
    passes,
    support::*,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Exile, Graveyard, Hand, Library};
use rustmage_core::{cards::*, engine::*};

#[test]
fn bounty_draws_before_milling_and_uses_the_chosen_players_library() {
    for player in [P, Q] {
        let mut game = scenario(P);
        let own = game.state.players[0].library.clone();
        let theirs = game.state.players[1].library.clone();
        let spell = put(&mut game, P, "Thassa's Bounty", Hand);
        cast(&mut game, spell, Some(Target::Player(player)));
        settle(&mut game);
        assert_eq!(game.state.players[0].cards_drawn_this_turn, 3);
        assert_eq!(game.state.players[1].cards_drawn_this_turn, 0);
        for &card in own.iter().rev().take(3) {
            assert_eq!(game.object_view(card).zone, Hand);
        }
        for &card in own.iter().rev().skip(3).take(3) {
            assert_eq!(
                game.object_view(card).zone,
                if player == P { Graveyard } else { Library }
            );
        }
        for &card in theirs.iter().rev().take(3) {
            assert_eq!(
                game.object_view(card).zone,
                if player == Q { Graveyard } else { Library }
            );
        }
        assert_eq!(game.library_card_count(P) + game.library_card_count(Q), 10);
    }
}

#[test]
fn centaur_mills_the_selected_player_even_with_fewer_than_four_cards() {
    for (owner, count) in [(P, 8), (Q, 2)] {
        let mut game = scenario(P);
        while game.library_card_count(owner) > count {
            let id = *game.state.players[owner.index()].library.last().unwrap();
            game.move_object(id, Exile);
        }
        let cards = game.state.players[owner.index()].library.clone();
        let centaur = put(&mut game, P, "Returned Centaur", Hand);
        cast(&mut game, centaur, None);
        passes(&mut game);
        assert_eq!(stats(&game, centaur), (2, 4));
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(centaur),
            },
        );
        aim(&mut game, Target::Player(owner));
        settle(&mut game);
        for (position, &card) in cards.iter().rev().enumerate() {
            assert_eq!(
                game.object_view(card).zone,
                if position < 4 { Graveyard } else { Library }
            );
        }
        assert_eq!(game.library_card_count(owner.other()), 8);
        assert!(!game.state.players[owner.index()].attempted_empty_draw);
    }
}

#[test]
fn read_the_bones_keeps_the_look_private_then_draws_and_loses_life() {
    let mut game = scenario(P);
    let next = put(&mut game, P, "Mountain", Library);
    let bottom = put(&mut game, P, "Swamp", Library);
    let top = put(&mut game, P, "Island", Library);
    let spell = put(&mut game, P, "Read the Bones", Hand);
    cast(&mut game, spell, None);
    passes(&mut game);
    let look = game.observe(P).library_choice.unwrap();
    assert_eq!(look.remaining.len(), 2);
    assert!(!look.surveil);
    assert!(game.observe(Q).library_choice.is_none());
    assert!(
        !game
            .observe(Q)
            .objects
            .iter()
            .any(|o| [top, bottom].contains(&o.id))
    );
    assert_eq!(game.state.players[0].cards_drawn_this_turn, 0);
    assert_eq!(game.state.players[0].life, 20);
    let place = |card, destination| Action::ArrangeLibrary { card, destination };
    reject(&mut game, place(next, LibraryDestination::Top));
    branch(&mut game, place(bottom, LibraryDestination::Bottom));
    branch(&mut game, place(top, LibraryDestination::Top));
    settle(&mut game);
    assert_eq!(game.state.players[0].library.first(), Some(&bottom));
    for card in [top, next] {
        assert_eq!(game.object_view(card).zone, Hand);
    }
    assert_eq!(game.state.players[0].cards_drawn_this_turn, 2);
    assert_eq!(game.state.players[0].life, 18);
    assert_eq!(game.state.players[1].life, 20);
}

#[test]
fn march_can_choose_none_and_rechecks_each_graveyard_incarnation() {
    let mut game = scenario(P);
    let [a, b, extra] =
        ["Bear Cub", "Hill Giant", "Serra Angel"].map(|name| put(&mut game, P, name, Graveyard));
    let land = put(&mut game, P, "Forest", Graveyard);
    let foreign = put(&mut game, Q, "Bear Cub", Graveyard);
    let spell = put(&mut game, P, "March of the Returned", Hand);
    let select = |card| Action::ChooseTarget {
        target: Target::Card(card),
    };
    act(&mut game, Action::AnnounceCast { card: spell });
    for wrong in [land, foreign] {
        reject(&mut game, select(wrong));
    }
    let mut none = game.clone();
    choose_targets(&mut none, &[]);
    pay(&mut none);
    settle(&mut none);
    assert_eq!(none.object_view(spell).zone, Graveyard);
    assert_eq!(none.object_view(a).zone, Graveyard);

    branch(&mut game, select(a));
    reject(&mut game, select(a));
    let mut one = game.clone();
    act(&mut one, Action::FinishTargets);
    pay(&mut one);
    settle(&mut one);
    assert_eq!(one.object_view(a).zone, Hand);
    assert_eq!(one.object_view(b).zone, Graveyard);

    choose_targets(&mut game, &[Target::Card(b)]);
    reject(&mut game, select(extra));
    pay(&mut game);
    let mut both = game.clone();
    settle(&mut both);
    assert_eq!(both.object_view(a).zone, Hand);
    assert_eq!(both.object_view(b).zone, Hand);
    game.move_object(a, Exile);
    game.move_object(a, Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(a).zone, Graveyard);
    assert_eq!(game.object_view(b).zone, Hand);
}

#[test]
fn lash_kills_at_zero_toughness_and_expires_on_survivors() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Lash of the Whip", Hand);
    let angel = put(&mut game, Q, "Serra Angel", Battlefield);
    let dino = put(&mut game, P, "Colossal Dreadmaw", Battlefield);
    let mut lethal = game.clone();
    cast(&mut lethal, spell, Some(Target::Card(angel)));
    settle(&mut lethal);
    assert_eq!(lethal.object_view(angel).zone, Graveyard);
    cast(&mut game, spell, Some(Target::Card(dino)));
    settle(&mut game);
    assert_eq!(stats(&game, dino), (2, 2));
    assert_eq!(game.object_view(dino).damage, 0);
    game.finish_cleanup();
    assert_eq!(stats(&game, dino), (6, 6));
}

#[test]
fn cure_gains_life_through_prevention_but_requires_a_legal_target() {
    for (prevent, leave, damage, life) in [
        (false, false, 2, 22),
        (true, false, 0, 22),
        (false, true, 0, 20),
    ] {
        let mut game = scenario(P);
        let giant = put(&mut game, Q, "Hill Giant", Battlefield);
        let target = Some(Target::Card(giant));
        if prevent {
            let shield = put(&mut game, P, "Hold at Bay", Hand);
            cast(&mut game, shield, target);
            settle(&mut game);
        }
        let spell = put(&mut game, P, "Pharika's Cure", Hand);
        cast(&mut game, spell, target);
        if leave {
            game.move_object(giant, Exile);
        }
        settle(&mut game);
        assert_eq!(game.object_view(giant).damage, damage);
        assert_eq!(game.state.players[0].life, life);
        assert_eq!(game.state.players[1].life, 20);
    }
}

#[test]
fn vaporkin_can_block_only_the_flyer() {
    let mut game = scenario(P);
    let bear = put(&mut game, P, "Bear Cub", Battlefield);
    let angel = put(&mut game, P, "Serra Angel", Battlefield);
    let blocker = put(&mut game, Q, "Vaporkin", Battlefield);
    assert_eq!(stats(&game, blocker), (2, 1));
    assert!(game.keywords(blocker).contains(Keywords::FLYING));
    advance(&mut game, |g| g.state.pending == Pending::Attackers);
    for card in [bear, angel] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    advance(&mut game, |g| g.state.pending == Pending::Blockers);
    reject(
        &mut game,
        Action::Block {
            blocker,
            attacker: bear,
        },
    );
    branch(
        &mut game,
        Action::Block {
            blocker,
            attacker: angel,
        },
    );
    act(&mut game, Action::FinishBlockers);
}

#[test]
fn winds_rechecks_flying_and_marks_exactly_seven_damage() {
    let mut game = scenario(P);
    let ground = put(&mut game, Q, "Bear Cub", Battlefield);
    let flyer = put(&mut game, Q, "Colossal Dreadmaw", Battlefield);
    game.add_counter(flyer, CounterKind::PlusOne, 2);
    let aura = put(&mut game, P, "Flight", Hand);
    cast(&mut game, aura, Some(Target::Card(flyer)));
    settle(&mut game);
    let spell = put(&mut game, P, "Shredding Winds", Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(ground),
        },
    );
    aim(&mut game, Target::Card(flyer));
    pay(&mut game);
    let mut lost = game.clone();
    lost.move_object(aura, Graveyard);
    assert!(!lost.keywords(flyer).contains(Keywords::FLYING));
    settle(&mut lost);
    assert_eq!(lost.object_view(flyer).damage, 0);
    settle(&mut game);
    assert_eq!(game.object_view(flyer).damage, 7);
}

#[test]
fn disciple_uses_its_controllers_green_devotion_at_resolution() {
    let mut game = scenario(P);
    let own = put(&mut game, P, "Colossal Dreadmaw", Battlefield);
    put(&mut game, Q, "Colossal Dreadmaw", Battlefield);
    let disciple = put(&mut game, P, "Nylea's Disciple", Hand);
    cast(&mut game, disciple, None);
    passes(&mut game);
    assert_eq!(stats(&game, disciple), (3, 3));
    assert_eq!(game.state.players[0].life, 20);
    for (left, gain) in [(None, 4), (Some(disciple), 2), (Some(own), 2)] {
        let mut trial = game.clone();
        if let Some(id) = left {
            trial.move_object(id, Graveyard);
        }
        settle(&mut trial);
        assert_eq!(trial.state.players[0].life, 20 + gain);
        assert_eq!(trial.state.players[1].life, 20);
    }
}

#[test]
fn unicorn_taps_for_one_color_only_after_summoning_sickness_ends() {
    let mut game = scenario(P);
    let card = put(&mut game, P, "Opaline Unicorn", Hand);
    game.state.players[0].mana = [0, 0, 0, 0, 0, 3];
    cast(&mut game, card, None);
    settle(&mut game);
    assert_eq!(stats(&game, card), (1, 2));
    assert_eq!(game.object_view(card).kinds, ARTIFACT_KIND | CREATURE_KIND);
    let tap = |production| Action::ActivateMana {
        card,
        ability: 0,
        counter_payment: Counters::default(),
        payment: [0; 6],
        production,
    };
    reject(&mut game, tap([1, 0, 0, 0, 0, 0]));
    game.state.objects[card as usize].summoning_sick = false;
    reject(&mut game, tap([0, 0, 0, 0, 0, 1]));
    reject(&mut game, tap([0, 1, 1, 0, 0, 0]));
    for color in 0..5 {
        let mut trial = game.clone();
        let mut production = [0; 6];
        production[color] = 1;
        branch(&mut trial, tap(production));
        assert!(trial.object_view(card).tapped);
        assert_eq!(trial.state.players[0].mana, production);
        reject(&mut trial, tap(production));
    }
}
