use super::*;

#[test]
fn vanguard_grows_when_attacking_and_reprisal_still_draws_against_indestructible() {
    let mut game = scenario(P);
    let vanguard = battlefield(&mut game, "Adanto Vanguard");
    let reprisal = put(&mut game, O, "Bright Reprisal", Zone::Hand);
    assert_eq!(stats(&game, vanguard), (1, 1));
    declare(&mut game, &[vanguard]);
    assert_eq!(stats(&game, vanguard), (3, 1));
    act(&mut game, activation(vanguard, 0));
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 16);
    assert!(
        game.object_view(vanguard)
            .keywords
            .contains(Keywords::INDESTRUCTIBLE)
    );
    act(&mut game, Action::Pass);
    game.state.players[O.index()].mana = [8; 6];
    cast(&mut game, reprisal, Some(Target::Card(vanguard)));
    settle(&mut game);
    assert_eq!(game.state.players[O.index()].cards_drawn_this_turn, 1);
    assert_eq!(game.object_view(vanguard).zone, Zone::Battlefield);
    game.remove_from_combat(vanguard, game.object_ref(vanguard));
    assert_eq!(stats(&game, vanguard), (1, 1));
}

#[test]
fn aegisaur_enrage_counters_every_other_friendly_creature_after_actual_damage() {
    let mut game = scenario(P);
    let aegisaur = battlefield(&mut game, "Bellowing Aegisaur");
    let friend = battlefield(&mut game, "Grizzly Bears");
    let enemy = put(&mut game, O, "Grizzly Bears", Zone::Battlefield);
    let shock = hand(&mut game, "Shock");
    cast(&mut game, shock, Some(Target::Card(aegisaur)));
    settle(&mut game);
    assert_eq!(stats(&game, aegisaur), (3, 5));
    assert_eq!(game.object_view(aegisaur).damage, 2);
    assert_eq!(stats(&game, friend), (3, 3));
    assert_eq!(stats(&game, enemy), (2, 2));
}

#[test]
fn bishop_can_return_the_exact_small_creature_it_targeted_on_attack() {
    let mut game = scenario(P);
    let bishop = battlefield(&mut game, "Bishop of Rebirth");
    let small = put(&mut game, P, "Grizzly Bears", Zone::Graveyard);
    let big = put(&mut game, P, "Colossal Dreadmaw", Zone::Graveyard);
    let enemy = put(&mut game, O, "Grizzly Bears", Zone::Graveyard);
    declare(&mut game, &[bishop]);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(big),
        },
    );
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(small),
        },
    );
    assert!(!game.object_view(bishop).tapped);
    pass_pair(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    assert_eq!(decline.object_view(small).zone, Zone::Graveyard);
    act(&mut game, Action::ChooseOptional { accept: true });
    settle(&mut game);
    assert_eq!(game.object_view(small).zone, Zone::Battlefield);
}

#[test]
fn saboteur_buys_evasion_and_may_loot_after_actual_combat_damage() {
    let mut game = scenario(P);
    let agent = battlefield(&mut game, "Daring Saboteur");
    let discard = hand(&mut game, "Forest");
    let blocker = put(&mut game, O, "Grizzly Bears", Zone::Battlefield);
    declare(&mut game, &[agent]);
    game.state.players[P.index()].mana = [0, 1, 0, 0, 0, 2];
    act(&mut game, activation(agent, 0));
    pay(&mut game);
    settle(&mut game);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::Block {
            blocker,
            attacker: agent,
        },
    );
    act(&mut game, Action::FinishBlockers);
    for _ in 0..6 {
        if game
            .legal_actions()
            .contains(&Action::ChooseOptional { accept: true })
        {
            break;
        }
        act(&mut game, Action::Pass);
    }
    assert_eq!(game.state.players[O.index()].life, 18);
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    assert_eq!(decline.state.players[P.index()].cards_drawn_this_turn, 0);
    act(&mut game, Action::ChooseOptional { accept: true });
    act(&mut game, Action::Discard { card: discard });
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
}

#[test]
fn siren_uses_a_live_other_pirate_and_taps_two_exact_nonlands() {
    let mut game = scenario(P);
    let pirate = battlefield(&mut game, "Sailor of Means");
    let guard = battlefield(&mut game, "Grizzly Bears");
    let enemy = put(&mut game, O, "Colossal Dreadmaw", Zone::Battlefield);
    let island = battlefield(&mut game, "Island");
    let siren = hand(&mut game, "Dreamcaller Siren");
    cast(&mut game, siren, None);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(island),
        },
    );
    for id in [guard, enemy] {
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    let mut without_pirate = game.clone();
    without_pirate.move_object(pirate, Zone::Graveyard);
    settle(&mut without_pirate);
    assert!(!without_pirate.object_view(enemy).tapped);
    settle(&mut game);
    assert!(game.object_view(guard).tapped);
    assert!(game.object_view(enemy).tapped);
    assert!(!game.object_view(island).tapped);

    let mut blocks = scenario(O);
    let blocker = battlefield(&mut blocks, "Dreamcaller Siren");
    let ground = put(&mut blocks, O, "Grizzly Bears", Zone::Battlefield);
    let flyer = put(&mut blocks, O, "Air Elemental", Zone::Battlefield);
    declare(&mut blocks, &[ground, flyer]);
    pass_pair(&mut blocks);
    reject(
        &mut blocks,
        Action::Block {
            blocker,
            attacker: ground,
        },
    );
    act(
        &mut blocks,
        Action::Block {
            blocker,
            attacker: flyer,
        },
    );
}

#[test]
fn simultaneous_dreamcaller_copies_share_one_effective_pirate_count() {
    for (seasons, expected) in [(1, 10), (3, 40)] {
        let mut game = scenario(P);
        let original = put(&mut game, O, "Dreamcaller Siren", Zone::Battlefield);
        let rite = hand(&mut game, "Rite of Replication");
        for _ in 0..seasons {
            battlefield(&mut game, "Doubling Season");
        }
        for _ in 0..16 {
            battlefield(&mut game, "Grizzly Bears");
        }
        act(&mut game, Action::AnnounceCast { card: rite });
        act(&mut game, Action::ChooseKicker { pay: true });
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(original),
            },
        );
        pay(&mut game);
        Game::take_controlled_pirate_count_rows();
        pass_pair(&mut game);
        while matches!(game.state.pending, Pending::Replacement { .. }) {
            choose(&mut game, |action| {
                matches!(
                    action,
                    Action::ChooseReplacement { .. }
                        | Action::ChooseResolvedTokenReplacement { .. }
                )
            });
        }
        let rows = Game::take_controlled_pirate_count_rows();
        eprintln!("Dreamcaller Pirate count rows at width {expected}: {rows}");
        let copies: std::collections::BTreeSet<_> = game
            .observe(P)
            .objects
            .into_iter()
            .filter(|row| {
                row.zone == Zone::Battlefield
                    && row.controller == P
                    && row.is_token()
                    && row.card == Card::from_catalogue_id(17321)
            })
            .map(|row| row.reference)
            .collect();
        assert_eq!(copies.len(), expected);

        while game.state.pending != Pending::Priority {
            choose(&mut game, |action| {
                matches!(action, Action::PutTrigger { .. } | Action::FinishTargets)
            });
        }
        let packets: Vec<_> = game.state.stack.iter().collect();
        assert_eq!(packets.len(), expected);
        let sources: std::collections::BTreeSet<_> = packets
            .iter()
            .map(|packet| packet.source.as_ref().unwrap().object)
            .collect();
        assert_eq!(sources, copies);
        assert_eq!(
            rows,
            game.state.objects.len(),
            "Pirate count at width {expected}"
        );
    }
}

#[test]
fn dreamcaller_guard_counts_kindred_and_rechecks_the_exact_source_after_reentry() {
    let mut game = scenario(P);
    let kindred = battlefield(&mut game, "Firdoch Core");
    let enemy = put(&mut game, O, "Grizzly Bears", Zone::Battlefield);
    let siren = hand(&mut game, "Dreamcaller Siren");
    assert!(!game.object_view(kindred).is_creature());
    cast(&mut game, siren, None);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    act(&mut game, Action::FinishTargets);
    let original = game.object_ref(siren);
    let mut sole_source = game.clone();
    sole_source.move_object(kindred, Zone::Graveyard);
    settle(&mut sole_source);
    assert!(!sole_source.object_view(enemy).tapped);

    let mut reentry = game;
    reentry.move_object(kindred, Zone::Graveyard);
    reentry.move_object(siren, Zone::Graveyard);
    reentry.move_object(siren, Zone::Battlefield);
    assert_ne!(reentry.object_ref(siren), original);
    settle(&mut reentry);
    assert!(reentry.object_view(enemy).tapped);
}

#[test]
fn skymarcher_can_pump_an_attacking_opponents_vampire() {
    let mut game = scenario(O);
    let skymarcher = battlefield(&mut game, "Duskborne Skymarcher");
    let vampire = put(&mut game, O, "Legion Conquistador", Zone::Battlefield);
    let bear = put(&mut game, O, "Grizzly Bears", Zone::Battlefield);
    declare(&mut game, &[vampire, bear]);
    act(&mut game, Action::Pass);
    game.state.players[P.index()].mana = [1, 0, 0, 0, 0, 0];
    act(&mut game, activation(skymarcher, 0));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(bear),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(vampire),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert!(game.object_view(skymarcher).tapped);
    assert_eq!(stats(&game, vampire), (3, 3));
}

#[test]
fn aerosaur_and_favorable_winds_follow_current_flying_while_lancer_checks_dinosaurs() {
    let mut game = scenario(P);
    let lancer = battlefield(&mut game, "Imperial Lancer");
    let bear = battlefield(&mut game, "Grizzly Bears");
    let opposing_flyer = put(&mut game, O, "Siren Stormtamer", Zone::Battlefield);
    let aerosaur = hand(&mut game, "Imperial Aerosaur");
    battlefield(&mut game, "Favorable Winds");
    assert!(
        !game
            .object_view(lancer)
            .keywords
            .contains(Keywords::DOUBLE_STRIKE)
    );
    cast(&mut game, aerosaur, None);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(aerosaur),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(bear),
        },
    );
    settle(&mut game);
    assert_eq!(stats(&game, bear), (4, 4));
    assert_eq!(stats(&game, aerosaur), (4, 4));
    assert_eq!(stats(&game, opposing_flyer), (1, 1));
    assert!(
        game.object_view(lancer)
            .keywords
            .contains(Keywords::DOUBLE_STRIKE)
    );
    game.move_object(aerosaur, Zone::Graveyard);
    assert!(
        !game
            .object_view(lancer)
            .keywords
            .contains(Keywords::DOUBLE_STRIKE)
    );
}

#[test]
fn fleet_swallower_rounds_a_target_library_up_and_ceratops_grants_bench_double_strike() {
    let mut game = scenario(P);
    let fleet = battlefield(&mut game, "Fleet Swallower");
    put(&mut game, O, "Forest", Zone::Library);
    declare(&mut game, &[fleet]);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(O),
        },
    );
    settle(&mut game);
    assert_eq!(game.state.players[O.index()].library.len(), 4);
    assert_eq!(game.state.players[P.index()].library.len(), 8);

    let mut game = scenario(P);
    let ceratops = battlefield(&mut game, "Goring Ceratops");
    let bear = battlefield(&mut game, "Grizzly Bears");
    let enemy = put(&mut game, O, "Grizzly Bears", Zone::Battlefield);
    assert!(
        game.object_view(ceratops)
            .keywords
            .contains(Keywords::DOUBLE_STRIKE)
    );
    declare(&mut game, &[ceratops]);
    settle(&mut game);
    assert!(
        game.object_view(bear)
            .keywords
            .contains(Keywords::DOUBLE_STRIKE)
    );
    assert!(
        !game
            .object_view(enemy)
            .keywords
            .contains(Keywords::DOUBLE_STRIKE)
    );
}

#[test]
fn glorifier_pays_separately_for_flying_and_vigilance_and_roar_untaps_its_friends() {
    let mut game = scenario(P);
    let glob = battlefield(&mut game, "Glorifier of Dusk");
    let friend = battlefield(&mut game, "Grizzly Bears");
    let enemy = put(&mut game, O, "Grizzly Bears", Zone::Battlefield);
    let roar = hand(&mut game, "Rallying Roar");
    for (ability, keyword) in [(0, Keywords::FLYING), (1, Keywords::VIGILANCE)] {
        act(&mut game, activation(glob, ability));
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(&mut game);
        }
        settle(&mut game);
        assert!(game.object_view(glob).keywords.contains(keyword));
    }
    assert_eq!(game.state.players[P.index()].life, 16);
    game.state.objects[friend as usize].tapped = true;
    game.state.objects[enemy as usize].tapped = true;
    cast(&mut game, roar, None);
    settle(&mut game);
    assert_eq!(stats(&game, friend), (3, 3));
    assert!(!game.object_view(friend).tapped);
    assert_eq!(stats(&game, enemy), (2, 2));
    assert!(game.object_view(enemy).tapped);
}

#[test]
fn aerialist_raid_enters_with_its_counter_and_ruin_mills_at_the_same_players_end_step() {
    let mut game = scenario(P);
    let ruin = battlefield(&mut game, "Navigator's Ruin");
    let attacker = battlefield(&mut game, "Grizzly Bears");
    let aerialist = hand(&mut game, "Storm Fleet Aerialist");
    let mut no_raid = game.clone();
    cast(&mut no_raid, aerialist, None);
    settle(&mut no_raid);
    assert_eq!(stats(&no_raid, aerialist), (1, 2));
    start_step(&mut no_raid, Step::End);
    assert!(no_raid.state.stack.is_empty());

    declare(&mut game, &[attacker]);
    start_step(&mut game, Step::Main2);
    game.state.players[P.index()].mana = [8; 6];
    cast(&mut game, aerialist, None);
    settle(&mut game);
    assert_eq!(stats(&game, aerialist), (2, 3));
    assert!(game.state.stack.is_empty());
    start_step(&mut game, Step::End);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(O),
        },
    );
    settle(&mut game);
    assert_eq!(game.state.players[O.index()].library.len(), 4);
    assert_eq!(game.object_view(ruin).zone, Zone::Battlefield);
}

#[test]
fn landing_transforms_from_three_declared_attackers_then_its_land_creates_lifelink_vampires() {
    let mut game = scenario(P);
    let landing = hand(&mut game, "Legion's Landing");
    cast(&mut game, landing, None);
    settle(&mut game);
    let vampire = Card::from_catalogue_id(5575);
    assert_eq!(count_card(&game, P, vampire), 1);
    let attackers = [
        battlefield(&mut game, "Grizzly Bears"),
        battlefield(&mut game, "Grizzly Bears"),
        battlefield(&mut game, "Grizzly Bears"),
    ];
    let reference = game.object_ref(landing);
    let mut two = game.clone();
    declare(&mut two, &attackers[..2]);
    settle(&mut two);
    assert_eq!(two.object_view(landing).name, "Legion's Landing");
    declare(&mut game, &attackers);
    settle(&mut game);
    assert_eq!(game.object_ref(landing), reference);
    assert_eq!(game.object_view(landing).name, "Adanto, the First Fort");
    let mut mana = game.clone();
    let white_before = mana.state.players[P.index()].mana[0];
    choose(&mut mana, |action| {
        matches!(action, Action::ActivateMana { card, production, .. }
        if *card == landing && *production == [1, 0, 0, 0, 0, 0])
    });
    assert_eq!(mana.state.players[P.index()].mana[0], white_before + 1);
    assert!(mana.object_view(landing).tapped);
    game.state.players[P.index()].mana = [1, 0, 0, 0, 0, 2];
    act(&mut game, activation(landing, 1));
    pay(&mut game);
    settle(&mut game);
    assert!(game.object_view(landing).tapped);
    assert_eq!(count_card(&game, P, vampire), 2);
    assert!(
        game.observe(P)
            .objects
            .iter()
            .any(|row| row.zone == Zone::Battlefield
                && row.card == vampire
                && row.keywords.contains(Keywords::LIFELINK))
    );
}
