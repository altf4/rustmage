use crate::flows::{
    advance, announce_activation, apply_raw_and_index, attack, checkpoint, choose_targets, resolve,
};
use crate::{cast_named, next_turn, passes, play, support::*};
use rustmage_core::{cards::*, engine::*};

pub(super) fn cycle(game: &mut Game, card: CardId) {
    announce_activation(game, card, 0);
    pay(game);
    assert_eq!(game.object_view(card).zone, Zone::Graveyard);
}

#[test]
fn cycling_creatures_choose_a_friendly_recipient_before_the_draw() {
    let p = Player::P1;
    for (name, price, kind, keyword, size) in [
        (
            "Void Beckoner",
            [0, 0, 1, 0, 0, 2],
            CounterKind::Deathtouch,
            Keywords::DEATHTOUCH,
            (8, 8),
        ),
        (
            "Sanctuary Smasher",
            [0, 0, 0, 1, 0, 2],
            CounterKind::FirstStrike,
            Keywords::FIRST_STRIKE,
            (6, 4),
        ),
    ] {
        let mut g = scenario(p);
        let body = play(&mut g, name, None);
        assert_eq!(stats(&g, body), size);
        assert!(g.keywords(body).contains(keyword));

        let mut g = scenario(p);
        let card = put(&mut g, p, name, Zone::Hand);
        let opponent = put(&mut g, p.other(), "Gloom Pangolin", Zone::Battlefield);
        g.state.players[1].mana = [0, 0, 0, 0, 0, 3];
        reject(
            &mut g,
            Action::AnnounceActivate {
                card,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        g.state.players[1].mana = price;
        let mut no_target = g.clone();
        cycle(&mut no_target, card);
        resolve(&mut no_target);
        assert_eq!(no_target.state.players[1].cards_drawn_this_turn, 1);
        assert!(no_target.object_view(opponent).counters.is_empty());

        let recipient = put(&mut g, p, "Gloom Pangolin", Zone::Battlefield);
        let alternative = put(&mut g, p, "Frenzied Raptor", Zone::Battlefield);
        cycle(&mut g, card);
        assert_eq!(g.state.players[1].mana, [0; 6]);
        checkpoint(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(recipient),
            },
        );
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(opponent),
            },
        );
        choose_targets(&mut g, &[Target::Card(recipient)]);
        assert_eq!(g.state.stack.len(), 2);
        let mut stale = g.clone();
        stale.move_object(recipient, Zone::Exile);
        stale.move_object(recipient, Zone::Battlefield);
        resolve(&mut stale);
        assert!(stale.object_view(recipient).counters.is_empty());
        assert_eq!(stale.state.players[1].cards_drawn_this_turn, 1);

        passes(&mut g);
        assert_eq!(g.state.players[1].cards_drawn_this_turn, 0);
        assert_eq!(g.object_view(recipient).counters, Counters::of(kind, 1));
        assert!(g.keywords(recipient).contains(keyword));
        assert!(g.object_view(alternative).counters.is_empty());
        resolve(&mut g);
        assert_eq!(g.state.players[1].cards_drawn_this_turn, 1);
    }
}

#[test]
fn stinger_and_marmoset_watch_each_friendly_cycle_even_a_second_stinger() {
    let p = Player::P0;
    let mut g = scenario(p);
    let stinger = play(&mut g, "Drannith Stinger", None);
    assert_eq!(stats(&g, stinger), (2, 2));
    let mut single = g.clone();
    let card = put(&mut single, p, "Drannith Stinger", Zone::Hand);
    cycle(&mut single, card);
    assert_eq!(single.state.stack.len(), 2);
    passes(&mut single);
    assert_eq!(single.state.players[1].life, 19);
    assert_eq!(single.state.players[0].cards_drawn_this_turn, 0);
    settle(&mut single);

    let monkey = play(&mut g, "Prickly Marmoset", None);
    assert!(g.keywords(monkey).contains(Keywords::FIRST_STRIKE));
    let mut discarded = g.clone();
    let card = put(&mut discarded, p, "Lava Serpent", Zone::Hand);
    let second = put(&mut discarded, p, "Drannith Stinger", Zone::Hand);
    cast_named(&mut discarded, "Mind Rot", Some(Target::Player(p)));
    passes(&mut discarded);
    act(&mut discarded, Action::Discard { card });
    act(&mut discarded, Action::Discard { card: second });
    resolve(&mut discarded);
    assert_eq!(stats(&discarded, monkey), (2, 3));
    assert_eq!(discarded.state.players[1].life, 20);

    for (name, power, life) in [("Drannith Stinger", 4, 19), ("Lava Serpent", 6, 18)] {
        let card = put(&mut g, p, name, Zone::Hand);
        cycle(&mut g, card);
        resolve(&mut g);
        assert_eq!(stats(&g, monkey), (power, 3));
        assert_eq!(g.state.players[1].life, life);
        assert_eq!(g.state.players[0].life, 20);
    }
    let enemy = put(&mut g, p.other(), "Lava Serpent", Zone::Hand);
    act(&mut g, Action::Pass);
    cycle(&mut g, enemy);
    resolve(&mut g);
    assert_eq!(stats(&g, monkey), (6, 3));
    assert_eq!(g.state.players[1].life, 18);
    assert_eq!(g.state.players[1].cards_drawn_this_turn, 1);
    next_turn(&mut g);
    assert_eq!(stats(&g, monkey), (2, 3));
}

#[test]
fn reptilian_reflection_can_decline_then_animate_repeatedly_and_attack_right_away() {
    let p = Player::P0;
    let mut g = scenario(p);
    let reflection = play(&mut g, "Reptilian Reflection", None);
    let serpent = play(&mut g, "Lava Serpent", None);
    assert_eq!(stats(&g, serpent), (5, 5));
    assert!(g.keywords(serpent).contains(Keywords::HASTE));
    g.add_counter(reflection, CounterKind::PlusOne, 1);
    for accept in [false, true, true] {
        let card = put(&mut g, p, "Drannith Stinger", Zone::Hand);
        cycle(&mut g, card);
        let choice = Action::ChooseOptional { accept };
        checkpoint(&mut g, choice.clone());
        apply_raw_and_index(&mut g, choice);
        resolve(&mut g);
        assert_eq!(
            g.object_view(reflection).kinds,
            if accept { 32 | 1 } else { 32 }
        );
        assert_eq!(g.object_view(reflection).has_subtype("Dinosaur"), accept);
        if accept {
            assert_eq!(stats(&g, reflection), (6, 5));
            assert!(
                g.keywords(reflection)
                    .contains(Keywords::HASTE.union(Keywords::TRAMPLE))
            );
        }
    }
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    act(&mut g, Action::Attack { card: serpent });
    act(&mut g, Action::Attack { card: reflection });
    act(&mut g, Action::FinishAttackers);
    advance(&mut g, |g| g.state.step == Step::Main2);
    assert_eq!(g.state.players[1].life, 9);
    next_turn(&mut g);
    assert_eq!(g.object_view(reflection).kinds, 32);
    assert_eq!(g.counter_count(reflection, CounterKind::PlusOne), 1);
    assert!(!g.object_view(reflection).has_subtype("Dinosaur"));
    assert!(
        !g.keywords(reflection)
            .intersects(Keywords::TRAMPLE.union(Keywords::HASTE))
    );
}

#[test]
fn yidaro_counts_names_across_turns_and_only_returns_the_exact_fourth_copy_before_the_draw() {
    const NAME: &str = "Yidaro, Wandering Monster";
    let p = Player::P0;
    let mut g = scenario(p);
    let mut ordinary = g.clone();
    let cast_body = play(&mut ordinary, NAME, None);
    assert_eq!(stats(&ordinary, cast_body), (8, 8));
    assert!(
        ordinary
            .keywords(cast_body)
            .contains(Keywords::TRAMPLE.union(Keywords::HASTE))
    );
    for count in 1..=4 {
        if count == 3 {
            next_turn(&mut g);
            g.state.players[1].mana = [0, 0, 0, 1, 0, 1];
            let other = put(&mut g, p.other(), NAME, Zone::Hand);
            cycle(&mut g, other);
            passes(&mut g);
            assert_eq!(g.object_view(other).zone, Zone::Library);
            settle(&mut g);
            next_turn(&mut g);
        }
        g.state.players[0].mana = [0, 0, 0, 1, 0, 1];
        let draws = g.state.players[0].cards_drawn_this_turn;
        let card = put(&mut g, p, NAME, Zone::Hand);
        cycle(&mut g, card);
        assert_eq!(g.state.players[0].mana, [0; 6]);
        assert_eq!(g.state.stack.len(), 2);
        let history = g.observe(p.other()).cycling_history;
        assert_eq!(
            history
                .iter()
                .find(|h| h.player == p && h.name == NAME)
                .unwrap()
                .count,
            count
        );
        let mut stale = g.clone();
        stale.move_object(card, Zone::Exile);
        stale.move_object(card, Zone::Graveyard);
        let rng = stale.state.rng;
        passes(&mut stale);
        assert_eq!(stale.object_view(card).zone, Zone::Graveyard);
        assert_eq!(stale.state.rng != rng, count < 4);
        act(&mut g, Action::Pass);
        apply_raw_and_index(&mut g, Action::Pass);
        assert_eq!(g.state.players[0].cards_drawn_this_turn, draws);
        assert_eq!(
            g.object_view(card).zone,
            if count < 4 {
                Zone::Library
            } else {
                Zone::Battlefield
            }
        );
        settle(&mut g);
        assert_eq!(g.state.players[0].cards_drawn_this_turn, draws + 1);
        if count == 4 {
            attack(&mut g, card);
            advance(&mut g, |g| g.state.step == Step::Main2);
            assert_eq!(g.state.players[1].life, 12);
        }
    }
}

#[test]
fn overlapping_yidaro_triggers_use_the_live_count_and_each_returns_its_own_discard() {
    const NAME: &str = "Yidaro, Wandering Monster";
    let p = Player::P1;
    let mut g = scenario(p);
    for _ in 0..2 {
        let card = put(&mut g, p, NAME, Zone::Hand);
        cycle(&mut g, card);
        settle(&mut g);
    }
    let third = put(&mut g, p, NAME, Zone::Hand);
    let fourth = put(&mut g, p, NAME, Zone::Hand);
    cycle(&mut g, third);
    cycle(&mut g, fourth);
    assert_eq!(g.state.stack.len(), 4);
    passes(&mut g);
    assert_eq!(g.object_view(fourth).zone, Zone::Battlefield);
    assert_eq!(g.object_view(third).zone, Zone::Graveyard);
    passes(&mut g);
    assert_eq!(g.state.players[1].cards_drawn_this_turn, 3);
    passes(&mut g);
    assert_eq!(g.state.pending, Pending::Legend { player: p });
    for (keep, discarded) in [(third, fourth), (fourth, third)] {
        let mut branch = g.clone();
        let object = branch.object_ref(keep);
        apply_raw_and_index(&mut branch, Action::KeepLegend { object });
        settle(&mut branch);
        assert_eq!(branch.object_view(keep).zone, Zone::Battlefield);
        assert_eq!(branch.object_view(discarded).zone, Zone::Graveyard);
        assert_eq!(branch.state.players[1].cards_drawn_this_turn, 4);
    }
}
