use super::*;

#[test]
fn hand_margins_are_measured_after_casting_and_the_two_symmetric_spells_use_the_right_players() {
    let p = Player::P1;
    let q = p.other();
    for (name, extra, ours, theirs, life) in [
        ("Teachings of the Archaics", 0, 0, 0, 20),
        ("Teachings of the Archaics", 1, 2, 0, 20),
        ("Teachings of the Archaics", 3, 2, 0, 20),
        ("Teachings of the Archaics", 4, 3, 0, 20),
        ("Crushing Disappointment", 0, 2, 0, 18),
        ("Secret Rendezvous", 0, 3, 3, 20),
    ] {
        let mut game = scenario(p);
        let spell = put(&mut game, p, name, Zone::Hand);
        for _ in 0..extra {
            put(&mut game, q, "Swamp", Zone::Hand);
        }
        if name == "Secret Rendezvous" {
            assert_eq!(visible(&game, p, spell).card, Card::from_catalogue_id(8722));
            act(&mut game, Action::AnnounceCast { card: spell });
            reject(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Player(p),
                },
            );
            act(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Player(q),
                },
            );
            finish_targets(&mut game);
        } else {
            cast(&mut game, spell, None);
        }
        settle(&mut game);
        let state = game.observe(p);
        assert_eq!(
            state.players[p.index()].cards_drawn_this_turn,
            ours,
            "{name} {extra}"
        );
        assert_eq!(state.players[q.index()].cards_drawn_this_turn, theirs);
        assert_eq!(
            (state.players[p.index()].life, state.players[q.index()].life),
            (life, life)
        );
    }
}

#[test]
fn a_private_spell_search_can_fail_and_a_required_graveyard_search_remembers_what_it_found() {
    let p = Player::P0;
    for from_library in ["Solve the Equation", "Oriq Loremage"] {
        let mut root = scenario(p);
        let spell = put(&mut root, p, "Shock", Zone::Library);
        let creature = put(&mut root, p, "Grizzly Bears", Zone::Library);
        let permanent = from_library == "Oriq Loremage";
        let source = put(
            &mut root,
            p,
            from_library,
            if permanent {
                Zone::Battlefield
            } else {
                Zone::Hand
            },
        );
        if permanent {
            act(&mut root, activate(source, 0));
            finish_if_asked(&mut root);
        } else {
            cast(&mut root, source, None);
        }
        reach(&mut root, &Action::ChooseSearch { card: spell });
        assert!(
            root.observe(p.other())
                .objects
                .iter()
                .all(|o| o.id != spell && o.id != creature)
        );
        if permanent {
            reject(&mut root, Action::FinishSearch);
        } else {
            reject(&mut root, Action::ChooseSearch { card: creature });
            let mut none = root.clone();
            act(&mut none, Action::FinishSearch);
            settle(&mut none);
            assert_eq!(none.observe(p).players[p.index()].hand_count, 0);
        }
        for selected in [spell, creature]
            .into_iter()
            .filter(|&id| permanent || id == spell)
        {
            let mut game = root.clone();
            act(&mut game, Action::ChooseSearch { card: selected });
            if game.legal_actions().contains(&Action::FinishSearch) {
                act(&mut game, Action::FinishSearch);
            }
            settle(&mut game);
            if permanent {
                assert_eq!(visible(&game, p.other(), selected).zone, Zone::Graveyard);
                assert_eq!(
                    visible(&game, p, source).counters.get(CounterKind::PlusOne),
                    u64::from(selected == spell)
                );
            } else {
                let seen = visible(&game, p.other(), selected);
                assert_eq!(seen.zone, Zone::Hand);
                assert!(game.observe(p.other()).known_hand.contains(&seen.reference));
            }
        }
    }
}

#[test]
fn looting_allows_the_new_card_to_be_discarded_and_frosted_targets_wake_only_the_second_time() {
    let p = Player::P1;
    let q = p.other();
    let mut game = scenario(p);
    let adept = put(&mut game, p, "Soothsayer Adept", Zone::Battlefield);
    let trickster = put(&mut game, p, "Frost Trickster", Zone::Hand);
    let expel = put(&mut game, p, "Expel", Zone::Hand);
    let top = put(&mut game, p, "Mountain", Zone::Library);
    let victim = put(&mut game, q, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut game, q, "Goblin Piker", Zone::Battlefield);
    act(&mut game, activate(adept, 0));
    reject(
        &mut game,
        Action::PayCosts {
            payment: [0, 0, 0, 0, 0, 2],
        },
    );
    act(
        &mut game,
        Action::PayCosts {
            payment: [0, 1, 0, 0, 0, 1],
        },
    );
    passes(&mut game);
    assert_eq!(visible(&game, p, top).zone, Zone::Hand);
    act(&mut game, Action::Discard { card: top });
    settle(&mut game);
    assert_eq!(visible(&game, p, top).zone, Zone::Graveyard);
    assert!(visible(&game, p, adept).tapped);
    cast(&mut game, trickster, None);
    reach(&mut game, &target(victim));
    reject(&mut game, target(adept));
    act(&mut game, target(victim));
    finish_if_asked(&mut game);
    settle(&mut game);
    assert!(
        visible(&game, p, trickster)
            .keywords
            .contains(Keywords::FLYING)
    );
    assert!(visible(&game, p, victim).tapped);
    let mut exile = game.clone();
    act(&mut exile, Action::AnnounceCast { card: expel });
    reject(&mut exile, target(other));
    act(&mut exile, target(victim));
    finish_targets(&mut exile);
    settle(&mut exile);
    assert_eq!(visible(&exile, p, victim).zone, Zone::Exile);
    next_main(&mut game, q);
    assert!(visible(&game, p, victim).tapped);
    next_main(&mut game, p);
    next_main(&mut game, q);
    assert!(!visible(&game, p, victim).tapped);
}

#[test]
fn the_fractal_counts_only_its_owners_spells_in_the_two_relevant_zones() {
    let p = Player::P1;
    for (grave, exile) in [(0, 0), (2, 3)] {
        let mut game = scenario(p);
        let spell = put(&mut game, p, "Serpentine Curve", Zone::Hand);
        for _ in 0..grave {
            put(&mut game, p, "Shock", Zone::Graveyard);
        }
        for _ in 0..exile {
            put(&mut game, p, "Divination", Zone::Exile);
        }
        for zone in [Zone::Graveyard, Zone::Exile] {
            put(&mut game, p.other(), "Divination", zone);
            put(&mut game, p, "Grizzly Bears", zone);
        }
        cast(&mut game, spell, None);
        settle(&mut game);
        let public = game.observe(p.other());
        let fractal = public
            .objects
            .iter()
            .find(|o| o.is_token() && o.zone == Zone::Battlefield)
            .unwrap();
        assert_eq!(fractal.card, Card::from_catalogue_id(5347));
        assert_eq!((fractal.controller, fractal.colors), (p, 18));
        assert_eq!(
            fractal.counters.get(CounterKind::PlusOne),
            1 + grave + exile
        );
        assert_eq!(
            (fractal.power, fractal.toughness),
            (i128::from(1 + grave + exile), i128::from(1 + grave + exile))
        );
    }
}

#[test]
fn go_blank_exiles_the_chosen_discards_and_familiar_uses_its_limit_for_the_whole_turn() {
    let p = Player::P0;
    let q = p.other();
    let mut game = scenario(p);
    let ours = put(&mut game, p, "Stonebinder's Familiar", Zone::Battlefield);
    let theirs = put(&mut game, q, "Stonebinder's Familiar", Zone::Battlefield);
    let old = put(&mut game, q, "Shock", Zone::Graveyard);
    let hand = ["Mountain", "Island", "Forest"].map(|n| put(&mut game, q, n, Zone::Hand));
    let spell = put(&mut game, p, "Go Blank", Zone::Hand);
    let exile = put(&mut game, p, "Resculpt", Zone::Hand);
    cast(&mut game, spell, Some(Target::Player(q)));
    passes(&mut game);
    assert_eq!(game.actor(), Some(q));
    act(&mut game, Action::Discard { card: hand[1] });
    act(&mut game, Action::Discard { card: hand[2] });
    settle(&mut game);
    for id in [old, hand[1], hand[2]] {
        assert_eq!(visible(&game, p, id).zone, Zone::Exile);
    }
    assert_eq!(visible(&game, q, hand[0]).zone, Zone::Hand);
    assert_eq!(
        visible(&game, p, ours).counters.get(CounterKind::PlusOne),
        1
    );
    assert_eq!(
        visible(&game, p, theirs).counters.get(CounterKind::PlusOne),
        0
    );
    cast(&mut game, exile, Some(Target::Card(theirs)));
    settle(&mut game);
    assert_eq!(
        visible(&game, p, ours).counters.get(CounterKind::PlusOne),
        1
    );
}

#[test]
fn flunk_reads_the_targets_controller_and_never_improves_a_creature_with_a_large_hand() {
    let p = Player::P1;
    let q = p.other();
    for (size, final_power) in [(4, 2), (7, 5), (8, 5)] {
        let mut game = scenario(p);
        for _ in 0..size {
            put(&mut game, q, "Island", Zone::Hand);
        }
        let creature = put(&mut game, q, "Shivan Dragon", Zone::Battlefield);
        let spell = put(&mut game, p, "Flunk", Zone::Hand);
        cast(&mut game, spell, Some(Target::Card(creature)));
        settle(&mut game);
        let view = visible(&game, p, creature);
        assert_eq!((view.power, view.toughness), (final_power, final_power));
        next_main(&mut game, q);
        assert_eq!(visible(&game, p, creature).power, 5);
    }
}

#[test]
fn specter_uses_the_opponent_target_twice_without_tapping_and_lifelink_checks_whose_turn_it_is() {
    let p = Player::P0;
    let q = p.other();
    let mut game = scenario(p);
    let specter = put(&mut game, p, "Specter of the Fens", Zone::Battlefield);
    let ours = put(&mut game, p, "Leech Fanatic", Zone::Battlefield);
    let theirs = put(&mut game, q, "Leech Fanatic", Zone::Battlefield);
    assert!(
        visible(&game, p, specter)
            .keywords
            .contains(Keywords::FLYING)
    );
    for _ in 0..2 {
        act(&mut game, activate(specter, 0));
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(p),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(q),
            },
        );
        finish_targets(&mut game);
        settle(&mut game);
    }
    assert!(!visible(&game, q, specter).tapped);
    let view = game.observe(q);
    assert_eq!(
        (view.players[p.index()].life, view.players[q.index()].life),
        (24, 16)
    );
    for (seat, own, other) in [(p, ours, theirs), (q, theirs, ours)] {
        next_main(&mut game, seat);
        assert!(
            visible(&game, seat, own)
                .keywords
                .contains(Keywords::LIFELINK)
        );
        assert!(
            !visible(&game, seat, other)
                .keywords
                .contains(Keywords::LIFELINK)
        );
    }
}
