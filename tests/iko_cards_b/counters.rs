use crate::flows::{advance, apply_raw_and_index, attack};
use crate::{cast_named, entry_mode, next_turn, passes, play, support::*};
use rustmage_core::{cards::*, engine::*};

#[test]
fn entry_options_put_only_the_chosen_bundle_on_the_new_permanent() {
    let p = Player::P1;
    for (name, size, options) in [
        (
            "Boot Nipper",
            (2, 1),
            vec![
                (
                    Counters::of(CounterKind::Deathtouch, 1),
                    Keywords::DEATHTOUCH,
                ),
                (Counters::of(CounterKind::Lifelink, 1), Keywords::LIFELINK),
            ],
        ),
        (
            "Ferocious Tigorilla",
            (4, 3),
            vec![
                (Counters::of(CounterKind::Trample, 1), Keywords::TRAMPLE),
                (Counters::of(CounterKind::Menace, 1), Keywords::MENACE),
            ],
        ),
        (
            "Grimdancer",
            (3, 3),
            vec![
                (
                    Counters::of(CounterKind::Menace, 1).with(CounterKind::Deathtouch, 1),
                    Keywords::MENACE.union(Keywords::DEATHTOUCH),
                ),
                (
                    Counters::of(CounterKind::Menace, 1).with(CounterKind::Lifelink, 1),
                    Keywords::MENACE.union(Keywords::LIFELINK),
                ),
                (
                    Counters::of(CounterKind::Deathtouch, 1).with(CounterKind::Lifelink, 1),
                    Keywords::DEATHTOUCH.union(Keywords::LIFELINK),
                ),
            ],
        ),
    ] {
        let mut game = scenario(p);
        let creature = cast_named(&mut game, name, None);
        passes(&mut game);
        assert_eq!(game.actor(), Some(p));
        assert_eq!(
            game.legal_actions()
                .iter()
                .filter(|a| matches!(a, Action::ChooseEntryValue { .. }))
                .count(),
            options.len(),
            "{name}"
        );
        reject(&mut game, entry_mode(options.len() as u16));
        reject(&mut game, Action::Pass);
        for (index, (inventory, keywords)) in options.into_iter().enumerate() {
            let mut child = game.clone();
            apply_raw_and_index(&mut child, entry_mode(index as u16));
            settle(&mut child);
            let view = child.object_view(creature);
            assert_eq!(view.zone, Zone::Battlefield);
            assert_eq!(stats(&child, creature), size, "{name}");
            assert_eq!(view.counters, inventory, "{name}");
            assert_eq!(view.keywords, keywords, "{name}");
        }
    }
}

#[test]
fn pangolin_and_raptor_have_their_printed_size_types_and_damage_thresholds() {
    let mut game = scenario(Player::P0);
    let pangolin = play(&mut game, "Gloom Pangolin", None);
    let raptor = play(&mut game, "Frenzied Raptor", None);
    assert_eq!(stats(&game, pangolin), (1, 5));
    assert_eq!(stats(&game, raptor), (4, 2));
    assert!(game.object_view(pangolin).has_subtype("Nightmare"));
    assert!(game.object_view(pangolin).has_subtype("Pangolin"));
    assert!(game.object_view(raptor).has_subtype("Dinosaur"));
    for card in [pangolin, pangolin, raptor] {
        play(&mut game, "Shock", Some(Target::Card(card)));
    }
    assert_eq!(game.object_view(pangolin).zone, Zone::Battlefield);
    assert_eq!(game.object_view(pangolin).damage, 4);
    assert_eq!(game.object_view(raptor).zone, Zone::Graveyard);
}

#[test]
fn unexpected_fangs_keeps_both_counters_after_combat_and_doubles_them_together() {
    let p = Player::P0;
    let mut game = scenario(p);
    let creature = put(&mut game, p, "Frenzied Raptor", Zone::Battlefield);
    let mut doubled = game.clone();
    put(&mut doubled, p, "Doubling Season", Zone::Battlefield);
    play(
        &mut doubled,
        "Unexpected Fangs",
        Some(Target::Card(creature)),
    );
    assert_eq!(
        doubled.object_view(creature).counters,
        Counters::of(CounterKind::PlusOne, 2).with(CounterKind::Lifelink, 2)
    );
    play(&mut game, "Unexpected Fangs", Some(Target::Card(creature)));
    attack(&mut game, creature);
    advance(&mut game, |g| g.state.step == Step::Main2);
    assert_eq!(game.state.players[0].life, 25);
    assert_eq!(game.state.players[1].life, 15);
    next_turn(&mut game);
    assert_eq!(stats(&game, creature), (5, 3));
    assert_eq!(
        game.object_view(creature).counters,
        Counters::of(CounterKind::PlusOne, 1).with(CounterKind::Lifelink, 1)
    );
}

#[test]
fn unlikely_aid_protects_from_destruction_but_not_zero_toughness() {
    let p = Player::P1;
    let mut game = scenario(p);
    let creature = put(&mut game, p.other(), "Frenzied Raptor", Zone::Battlefield);
    play(&mut game, "Unlikely Aid", Some(Target::Card(creature)));
    assert_eq!(stats(&game, creature), (6, 2));
    play(&mut game, "Murder", Some(Target::Card(creature)));
    assert_eq!(game.object_view(creature).zone, Zone::Battlefield);
    let mut shrunk = game.clone();
    play(&mut shrunk, "Dead Weight", Some(Target::Card(creature)));
    assert_eq!(shrunk.object_view(creature).zone, Zone::Graveyard);
    next_turn(&mut game);
    assert_eq!(stats(&game, creature), (4, 2));
    assert!(
        !game
            .object_view(creature)
            .keywords
            .contains(Keywords::INDESTRUCTIBLE)
    );
}

#[test]
fn momentum_rumbler_advances_on_the_next_attack_and_rechecks_after_heightened_reflexes() {
    let p = Player::P0;
    let mut game = scenario(p);
    let rumbler = put(&mut game, p, "Momentum Rumbler", Zone::Battlefield);
    attack(&mut game, rumbler);
    assert_eq!(game.state.stack.len(), 1);
    let mut interrupted = game.clone();
    interrupted.state.players[p.index()].mana = [0, 0, 0, 1, 0, 0];
    play(
        &mut interrupted,
        "Heightened Reflexes",
        Some(Target::Card(rumbler)),
    );
    assert_eq!(stats(&interrupted, rumbler), (4, 3));
    assert_eq!(
        interrupted.counter_count(rumbler, CounterKind::FirstStrike),
        1
    );
    assert!(
        !interrupted
            .object_view(rumbler)
            .keywords
            .contains(Keywords::DOUBLE_STRIKE)
    );
    advance(&mut interrupted, |g| g.state.step == Step::Main2);
    next_turn(&mut interrupted);
    assert_eq!(stats(&interrupted, rumbler), (3, 3));
    assert_eq!(
        interrupted.counter_count(rumbler, CounterKind::FirstStrike),
        1
    );
    settle(&mut game);
    assert_eq!(game.counter_count(rumbler, CounterKind::FirstStrike), 1);
    assert!(
        !game
            .object_view(rumbler)
            .keywords
            .contains(Keywords::DOUBLE_STRIKE)
    );
    advance(&mut game, |g| g.state.step == Step::Main2);
    assert_eq!(game.state.players[1].life, 17);
    next_turn(&mut game);
    next_turn(&mut game);
    attack(&mut game, rumbler);
    assert_eq!(game.state.stack.len(), 1);
    let mut removed = game.clone();
    removed.pay_counters(rumbler, &Counters::of(CounterKind::FirstStrike, 1));
    settle(&mut removed);
    assert!(
        !removed
            .object_view(rumbler)
            .keywords
            .contains(Keywords::DOUBLE_STRIKE)
    );
    assert_eq!(removed.counter_count(rumbler, CounterKind::FirstStrike), 0);
    settle(&mut game);
    assert!(
        game.object_view(rumbler)
            .keywords
            .contains(Keywords::DOUBLE_STRIKE)
    );
    advance(&mut game, |g| g.state.step == Step::Main2);
    assert_eq!(game.state.players[1].life, 11);
    next_turn(&mut game);
    assert!(
        !game
            .object_view(rumbler)
            .keywords
            .contains(Keywords::DOUBLE_STRIKE)
    );
    assert_eq!(game.counter_count(rumbler, CounterKind::FirstStrike), 1);
}

#[test]
fn copies_and_blinks_choose_independent_entry_counters_before_doubling() {
    let p = Player::P0;
    let mut g = scenario(p);
    let source = cast_named(&mut g, "Boot Nipper", None);
    passes(&mut g);
    act(&mut g, entry_mode(0));
    settle(&mut g);
    put(&mut g, p, "Doubling Season", Zone::Battlefield);

    let copy = cast_named(&mut g, "Mirrorhall Mimic", None);
    passes(&mut g);
    let original = g.object_ref(source);
    act(
        &mut g,
        Action::ChooseEntryCopy {
            object: Some(original),
        },
    );
    apply_raw_and_index(&mut g, entry_mode(1));
    settle(&mut g);
    assert_eq!(
        g.object_view(copy).counters,
        Counters::of(CounterKind::Lifelink, 2)
    );
    assert_eq!(
        g.object_view(source).counters,
        Counters::of(CounterKind::Deathtouch, 1)
    );

    cast_named(&mut g, "Planar Incision", Some(Target::Card(source)));
    passes(&mut g);
    apply_raw_and_index(&mut g, entry_mode(1));
    settle(&mut g);
    assert_ne!(g.object_ref(source), original);
    assert_eq!(
        g.object_view(source).counters,
        Counters::of(CounterKind::Lifelink, 2).with(CounterKind::PlusOne, 2)
    );
    assert_eq!(stats(&g, source), (4, 3));
}
