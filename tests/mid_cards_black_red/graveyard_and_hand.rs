use super::*;

fn flashback(g: &mut Game, card: CardId, targets: &[Target], materials: &[CardId]) {
    act(g, Action::AnnounceFlashback { card });
    for &target in targets {
        act(g, Action::ChooseTarget { target });
    }
    targets_done(g);
    costs(g, materials);
}

#[test]
fn a_life_only_mana_source_can_fund_flashback_but_not_a_spell_from_hand() {
    let p = Player::P0;
    let mut g = scenario(p);
    let lord = put(&mut g, p, "Lord of the Forsaken", Zone::Battlefield);
    let hand = put(&mut g, p, "Lightning Strike", Zone::Hand);
    let grave = put(&mut g, p, "Rotten Reunion", Zone::Graveyard);
    g.state.players[p.index()].mana = [0, 0, 0, 1, 0, 0];
    reject(&mut g, Action::AnnounceCast { card: hand });
    g.state.players[p.index()].mana = [0, 0, 1, 0, 0, 0];
    act(&mut g, Action::AnnounceFlashback { card: grave });
    targets_done(&mut g);
    let payment = Action::ActivateMana {
        card: lord,
        ability: 1,
        counter_payment: Counters::default(),
        payment: [0; 6],
        production: [0, 0, 0, 0, 0, 1],
    };
    assert!(g.legal_actions().contains(&payment));
    act(&mut g, payment);
    assert_eq!(life(&g, p), 19);
    costs(&mut g, &[]);
    settle(&mut g);
    assert_eq!(g.object_view(grave).zone, Zone::Exile);
}

#[test]
fn triskaidekaphile_uses_the_exact_upkeep_hand_and_grants_unlimited_cleanup() {
    let p = Player::P0;
    let mut g = scenario(p);
    let wizard = put(&mut g, p, "Triskaidekaphile", Zone::Battlefield);
    for _ in 0..12 {
        put(&mut g, p, "Forest", Zone::Hand);
    }
    assert_eq!(g.maximum_hand_size(p), None);
    step(&mut g, Step::Upkeep);
    assert!(g.state.stack.is_empty());
    act(&mut g, activation(wizard, 0));
    costs(&mut g, &[]);
    settle(&mut g);
    assert_eq!(g.hand_count(p), 13);
    step(&mut g, Step::Upkeep);
    let mut changed = g.clone();
    act(&mut changed, activation(wizard, 0));
    costs(&mut changed, &[]);
    settle(&mut changed);
    assert_eq!(changed.hand_count(p), 14);
    assert!(changed.outcome().is_none());
    settle(&mut g);
    assert_eq!(g.outcome(), Some(Outcome::Winner(p)));
}

#[test]
fn observer_and_lord_fund_only_their_permitted_spells() {
    let p = Player::P1;
    let mut g = scenario(p);
    let observer = put(&mut g, p, "Unblinking Observer", Zone::Battlefield);
    let creature = put(&mut g, p, "Lantern Bearer", Zone::Hand);
    let disturb = put(&mut g, p, "Lantern Bearer", Zone::Graveyard);
    let instant = put(&mut g, p, "Opt", Zone::Hand);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 2];
    act(
        &mut g,
        Action::ActivateMana {
            card: observer,
            ability: 0,
            counter_payment: Counters::default(),
            payment: [0; 6],
            production: [0, 1, 0, 0, 0, 0],
        },
    );
    reject(&mut g, Action::AnnounceCast { card: creature });
    assert!(
        g.legal_actions()
            .contains(&Action::AnnounceCast { card: instant })
    );
    let object = g.object_ref(disturb);
    act(
        &mut g,
        Action::AnnounceDisturb {
            object,
            flash_surcharge: false,
        },
    );
    choose_target(&mut g, Target::Card(observer));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(
        g.object_view(disturb).attached_to,
        Some(g.object_ref(observer))
    );

    let mut g = scenario(p);
    let lord = put(&mut g, p, "Lord of the Forsaken", Zone::Battlefield);
    let food = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    act(&mut g, activation(lord, 0));
    choose_target(&mut g, Target::Player(p.other()));
    costs(&mut g, &[food]);
    settle(&mut g);
    assert_eq!(g.state.players[p.other().index()].library.len(), 5);
    assert_eq!(g.object_view(food).zone, Zone::Graveyard);
    let hand = put(&mut g, p, "Lightning Strike", Zone::Hand);
    let grave = put(&mut g, p, "Rotten Reunion", Zone::Graveyard);
    g.state.players[p.index()].mana = [0, 0, 1, 1, 0, 0];
    act(
        &mut g,
        Action::ActivateMana {
            card: lord,
            ability: 1,
            counter_payment: Counters::default(),
            payment: [0; 6],
            production: [0, 0, 0, 0, 0, 1],
        },
    );
    assert_eq!(life(&g, p), 19);
    g.state.players[p.index()].mana[2] = 0;
    reject(&mut g, Action::AnnounceCast { card: hand });
    g.state.players[p.index()].mana[3] = 0;
    g.state.players[p.index()].mana[2] = 1;
    flashback(&mut g, grave, &[], &[]);
    settle(&mut g);
    assert_eq!(g.object_view(grave).zone, Zone::Exile);
}

#[test]
fn cutpurse_disturbs_into_an_exiling_flying_deathtouch_ghost() {
    let p = Player::P0;
    let mut g = scenario(p);
    let bear = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let other = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    damage(&mut g, other, Target::Card(bear), 1, false);
    let rogue = cast_named(&mut g, p, "Covert Cutpurse", None);
    pair(&mut g);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(other),
        },
    );
    choose_target(&mut g, Target::Card(bear));
    settle(&mut g);
    assert_eq!(g.object_view(bear).zone, Zone::Graveyard);
    g.move_object(rogue, Zone::Graveyard);
    let object = g.object_ref(rogue);
    act(
        &mut g,
        Action::AnnounceDisturb {
            object,
            flash_surcharge: false,
        },
    );
    pay(&mut g);
    settle(&mut g);
    assert_eq!(
        g.object_view(rogue).card,
        Card::from_name("Covetous Geist").unwrap()
    );
    assert!(
        g.keywords(rogue)
            .contains(Keywords::FLYING.union(Keywords::DEATHTOUCH))
    );
    assert_eq!(
        g.move_object(rogue, Zone::Graveyard).destination,
        Zone::Exile
    );
}

#[test]
fn crawl_rotten_reunion_and_abandon_the_post_respect_optional_targets_and_flashback() {
    let p = Player::P0;
    let mut g = scenario(p);
    let bear = put(&mut g, p, "Hill Giant", Zone::Graveyard);
    let zombie = put(&mut g, p, "Siege Zombie", Zone::Battlefield);
    let crawl = put(&mut g, p, "Crawl from the Cellar", Zone::Hand);
    announce(&mut g, crawl, &[Target::Card(bear), Target::Card(zombie)]);
    settle(&mut g);
    assert_eq!(g.object_view(bear).zone, Zone::Hand);
    assert_eq!(g.counter_count(zombie, CounterKind::PlusOne), 1);
    g.move_object(bear, Zone::Graveyard);
    flashback(&mut g, crawl, &[Target::Card(bear)], &[]);
    settle(&mut g);
    assert_eq!(g.object_view(crawl).zone, Zone::Exile);
    let reunion = put(&mut g, p, "Rotten Reunion", Zone::Hand);
    announce(&mut g, reunion, &[]);
    settle(&mut g);
    assert_eq!(tokens(&g, p, 8111).len(), 1);
    let grave = put(&mut g, p.other(), "Lightning Strike", Zone::Graveyard);
    flashback(&mut g, reunion, &[Target::Card(grave)], &[]);
    settle(&mut g);
    assert_eq!(
        (
            g.object_view(grave).zone,
            g.object_view(reunion).zone,
            tokens(&g, p, 8111).len()
        ),
        (Zone::Exile, Zone::Exile, 2)
    );
    let post = put(&mut g, p, "Abandon the Post", Zone::Hand);
    announce(&mut g, post, &[]);
    settle(&mut g);
    let a = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let b = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    flashback(&mut g, post, &[Target::Card(a), Target::Card(b)], &[]);
    settle(&mut g);
    assert_eq!(g.object_view(post).zone, Zone::Exile);
    attack(&mut g, &[zombie]);
    pair(&mut g);
    for blocker in [a, b] {
        reject(
            &mut g,
            Action::Block {
                blocker,
                attacker: zombie,
            },
        );
    }
}

#[test]
fn horde_creates_before_its_reflexive_graveyard_exile() {
    let p = Player::P1;
    let mut g = scenario(p);
    let a = put(&mut g, p, "Forest", Zone::Graveyard);
    let b = put(&mut g, p.other(), "Shock", Zone::Graveyard);
    cast_named(&mut g, p, "Diregraf Horde", None);
    pair(&mut g);
    pair(&mut g);
    assert_eq!(tokens(&g, p, 8111).len(), 2);
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(a),
        },
    );
    choose_target(&mut g, Target::Card(b));
    assert_eq!(g.object_view(a).zone, Zone::Graveyard);
    g.move_object(b, Zone::Hand);
    settle(&mut g);
    assert_eq!(
        (g.object_view(a).zone, g.object_view(b).zone),
        (Zone::Exile, Zone::Hand)
    );
}

#[test]
fn foul_play_checks_power_and_investigates_after_legal_destruction() {
    let p = Player::P0;
    let mut g = scenario(p);
    let small = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let big = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, p, "Foul Play", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(big),
        },
    );
    choose_target(&mut g, Target::Card(small));
    pay(&mut g);
    let mut invalid = g.clone();
    invalid.state.objects[small as usize].growth.power = 1;
    settle(&mut invalid);
    assert!(tokens(&invalid, p, 5296).is_empty());
    settle(&mut g);
    assert_eq!(g.object_view(small).zone, Zone::Graveyard);
    let clues = tokens(&g, p, 5296);
    assert_eq!(clues.len(), 1);
    act(&mut g, activation(clues[0], 0));
    costs(&mut g, &[]);
    settle(&mut g);
    assert_eq!(g.hand_count(p), 1);
}

#[test]
fn morbid_opportunist_records_a_whole_death_batch_in_linear_work() {
    let player = Player::P0;
    for width in [32, 128] {
        let mut game = scenario(player);
        put(&mut game, player, "Morbid Opportunist", Zone::Battlefield);
        let cards: Vec<_> = (0..width)
            .map(|_| put(&mut game, player.other(), "Bear Cub", Zone::Battlefield))
            .collect();
        let before = game.death_trigger_sources();
        let events = game.move_objects_raw(&cards, Zone::Graveyard);
        Game::take_membership_work();
        game.finish_zone_events(&events, &before);
        let (inserts, _) = Game::take_membership_work();
        assert_eq!(game.state.pending_triggers.len(), 1);
        let trigger = game.state.pending_triggers.last().unwrap();
        let objects = trigger.event_object.as_ref().unwrap();
        assert_eq!(objects.object, events[0].before.reference);
        // Both exact public incarnations survive on the one trigger.
        assert_eq!(
            objects.semantic_objects.as_ref().unwrap().len(),
            2 * width - 1
        );
        assert!(
            inserts <= width * 16,
            "{inserts} membership inserts for {width} deaths"
        );
    }
}

#[test]
fn ghoulish_procession_and_opportunist_handle_simultaneous_deaths_once_per_turn() {
    let p = Player::P1;
    let mut g = scenario(p);
    put(&mut g, p, "Morbid Opportunist", Zone::Battlefield);
    put(&mut g, p, "Ghoulish Procession", Zone::Battlefield);
    let a = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let b = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let c = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let before = g.death_trigger_sources();
    let events = g.move_objects_raw(&[a, b], Zone::Graveyard);
    g.finish_zone_events(&events, &before);
    g.prepare_triggers();
    resolve(&mut g);
    assert_eq!((tokens(&g, p, 8111).len(), g.hand_count(p)), (1, 1));
    g.move_object(c, Zone::Graveyard);
    g.prepare_triggers();
    resolve(&mut g);
    assert_eq!((tokens(&g, p, 8111).len(), g.hand_count(p)), (1, 1));
    g.finish_cleanup();
    let token = tokens(&g, p, 8111)[0];
    g.move_object(token, Zone::Graveyard);
    g.prepare_triggers();
    resolve(&mut g);
    assert_eq!((tokens(&g, p, 8111).len(), g.hand_count(p)), (0, 2));
}

#[test]
fn gisa_returns_only_the_creature_cards_exiled_by_this_incarnation() {
    let p = Player::P0;
    let mut g = scenario(p);
    let gisa = put(&mut g, p, "Gisa, Glorious Resurrector", Zone::Battlefield);
    let own = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let stale = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    assert_eq!(
        g.move_object(own, Zone::Graveyard).destination,
        Zone::Graveyard
    );
    for id in [enemy, stale] {
        assert_eq!(g.move_object(id, Zone::Graveyard).destination, Zone::Exile);
    }
    g.move_object(stale, Zone::Hand);
    g.move_object(stale, Zone::Exile);
    step(&mut g, Step::Upkeep);
    g.move_object(gisa, Zone::Hand);
    settle(&mut g);
    assert_eq!(
        (g.object_view(enemy).zone, g.object_view(enemy).controller),
        (Zone::Battlefield, p)
    );
    assert!(g.keywords(enemy).contains(Keywords::DECAYED));
    assert_eq!(g.object_view(stale).zone, Zone::Exile);
}

#[test]
fn trespasser_and_glutton_drain_for_the_actual_exiled_creatures_and_ward_themselves() {
    let p = Player::P1;
    for night in [false, true] {
        let mut g = scenario(p);
        if night {
            g.become_day_night(DayNight::Night);
        }
        let a = put(&mut g, p, "Hill Giant", Zone::Graveyard);
        let b = put(&mut g, p.other(), "Bear Cub", Zone::Graveyard);
        let wolf = cast_named(&mut g, p, "Graveyard Trespasser", None);
        pair(&mut g);
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(a),
            },
        );
        if night {
            act(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(b),
                },
            );
        }
        targets_done(&mut g);
        settle(&mut g);
        let count = if night { 2 } else { 1 };
        assert_eq!((life(&g, p), life(&g, p.other())), (20 + count, 20 - count));
        g.state.priority = p.other();
        let burn = put(&mut g, p.other(), "Shock", Zone::Hand);
        let discard = put(&mut g, p.other(), "Forest", Zone::Hand);
        cast(&mut g, burn, Some(Target::Card(wolf)));
        pair(&mut g);
        act(&mut g, Action::Discard { card: discard });
        settle(&mut g);
        assert_eq!(g.object_view(wolf).damage, 2);
        assert_eq!(g.object_view(discard).zone, Zone::Graveyard);
    }
}

#[test]
fn morkrut_behemoth_and_eaten_alive_allow_either_additional_cost() {
    let p = Player::P0;
    for (name, is_spell) in [("Morkrut Behemoth", false), ("Eaten Alive", true)] {
        for sacrifice in [false, true] {
            let mut g = scenario(p);
            let card = put(&mut g, p, name, Zone::Hand);
            let food = put(&mut g, p, "Bear Cub", Zone::Battlefield);
            let enemy = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
            act(&mut g, Action::AnnounceCast { card });
            act(
                &mut g,
                Action::ChooseSpellCost {
                    cost: if sacrifice { 0 } else { 1 },
                },
            );
            if is_spell {
                choose_target(&mut g, Target::Card(enemy));
            }
            costs(
                &mut g,
                if sacrifice {
                    std::slice::from_ref(&food)
                } else {
                    &[]
                },
            );
            let mana: u32 = g
                .state
                .stack
                .last()
                .unwrap()
                .cast
                .unwrap()
                .payment
                .into_iter()
                .sum();
            assert_eq!(
                mana,
                match (is_spell, sacrifice) {
                    (true, true) => 1,
                    (true, false) => 5,
                    (false, true) => 5,
                    (false, false) => 7,
                }
            );
            assert_eq!(g.on_battlefield(food), !sacrifice);
            settle(&mut g);
            if is_spell {
                assert_eq!(g.object_view(enemy).zone, Zone::Exile);
            } else {
                assert!(g.keywords(card).contains(Keywords::MENACE));
            }
        }
    }
}

#[test]
fn no_way_out_and_electric_revelation_charge_the_correct_hand() {
    let p = Player::P1;
    let mut g = scenario(p);
    let a = put(&mut g, p.other(), "Forest", Zone::Hand);
    let b = put(&mut g, p.other(), "Island", Zone::Hand);
    cast_named(&mut g, p, "No Way Out", Some(Target::Player(p.other())));
    pair(&mut g);
    for card in [a, b] {
        act(&mut g, Action::Discard { card });
    }
    settle(&mut g);
    assert_eq!(g.hand_count(p.other()), 0);
    assert_eq!(tokens(&g, p, 8111).len(), 1);
    let revelation = put(&mut g, p, "Electric Revelation", Zone::Hand);
    reject(&mut g, Action::AnnounceCast { card: revelation });
    let cost = put(&mut g, p, "Mountain", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: revelation });
    costs(&mut g, &[cost]);
    assert_eq!(g.object_view(cost).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.hand_count(p), 2);
    let cost = put(&mut g, p, "Island", Zone::Hand);
    flashback(&mut g, revelation, &[], &[cost]);
    settle(&mut g);
    assert_eq!(
        (
            g.object_view(revelation).zone,
            g.object_view(cost).zone,
            g.hand_count(p)
        ),
        (Zone::Exile, Zone::Graveyard, 4)
    );
}

#[test]
fn adversaries_store_the_number_of_payments_on_a_single_independent_trigger() {
    let p = Player::P0;
    for (name, black) in [
        ("Tainted Adversary", true),
        ("Bloodthirsty Adversary", false),
    ] {
        let mut g = scenario(p);
        let cheap = put(&mut g, p, "Shock", Zone::Graveyard);
        let costly = put(&mut g, p, "Vivisection", Zone::Graveyard);
        let source = cast_named(&mut g, p, name, None);
        pair(&mut g);
        pair(&mut g);
        let mut decline = g.clone();
        act(&mut decline, Action::ChooseX { value: 0 });
        settle(&mut decline);
        assert_eq!(decline.counter_count(source, CounterKind::PlusOne), 0);
        act(&mut g, Action::ChooseX { value: 2 });
        choose(&mut g, |a| matches!(a, Action::PayResolutionMana { .. }));
        if black {
            assert_eq!(g.state.stack.len(), 1);
            settle(&mut g);
            assert_eq!(tokens(&g, p, 8111).len(), 4);
        } else {
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(costly),
                },
            );
            choose_target(&mut g, Target::Card(cheap));
            pair(&mut g);
            assert_eq!(g.object_view(cheap).zone, Zone::Exile);
            let copies = g.observe(p).resolution_free_casts.unwrap().remaining;
            assert_eq!(copies.len(), 1);
            let object = copies[0];
            act(
                &mut g,
                Action::CastExiledDuringResolution {
                    object,
                    face: CastFace::Normal,
                },
            );
            choose_target(&mut g, Target::Player(p.other()));
            if matches!(g.state.pending, Pending::PayCosts { .. }) {
                pay(&mut g);
            }
            if g.legal_actions().contains(&Action::FinishResolutionCasts) {
                act(&mut g, Action::FinishResolutionCasts);
            }
            settle(&mut g);
            assert_eq!(life(&g, p.other()), 18);
        }
        assert_eq!(g.counter_count(source, CounterKind::PlusOne), 2);
    }
}

#[test]
fn seize_the_storm_elementals_track_both_owned_card_pools() {
    let p = Player::P1;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Shock", Zone::Graveyard);
    put(&mut g, p.other(), "Think Twice", Zone::Exile);
    put(&mut g, p, "Rotten Reunion", Zone::Exile);
    let storm = cast_named(&mut g, p, "Seize the Storm", None);
    settle(&mut g);
    let one = tokens(&g, p, 8112);
    assert_eq!(one.len(), 1);
    assert!(g.keywords(one[0]).contains(Keywords::TRAMPLE));
    assert_eq!(stats(&g, one[0]), (3, 3));
    g.move_object(spell, Zone::Exile);
    assert_eq!(stats(&g, one[0]), (2, 2));
    flashback(&mut g, storm, &[], &[]);
    settle(&mut g);
    assert_eq!(g.object_view(storm).zone, Zone::Exile);
    let both = tokens(&g, p, 8112);
    assert_eq!(both.len(), 2);
    for id in both {
        assert_eq!(stats(&g, id), (2, 2));
    }
}

#[test]
fn reprinted_vampires_and_duress_preserve_their_midnight_hunt_restrictions() {
    let p = Player::P1;
    let mut g = scenario(p);
    let thief = put(&mut g, p, "Stromkirk Bloodthief", Zone::Battlefield);
    let interloper = put(&mut g, p, "Vampire Interloper", Zone::Battlefield);
    let safe = put(&mut g, p.other(), "Hill Giant", Zone::Hand);
    let land = put(&mut g, p.other(), "Mountain", Zone::Hand);
    let spell = put(&mut g, p.other(), "Shock", Zone::Hand);
    cast_named(&mut g, p, "Duress", Some(Target::Player(p.other())));
    pair(&mut g);
    for id in [safe, land] {
        let object = g.object_ref(id);
        reject(&mut g, Action::ChooseRevealedDiscard { object });
    }
    let object = g.object_ref(spell);
    act(&mut g, Action::ChooseRevealedDiscard { object });
    settle(&mut g);
    assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
    let first = cast_named(&mut g, p, "Bloodtithe Collector", None);
    settle(&mut g);
    assert_eq!(g.hand_count(p.other()), 2);
    damage(&mut g, first, Target::Player(p.other()), 1, true);
    let second = cast_named(&mut g, p, "Bloodtithe Collector", None);
    pair(&mut g);
    pair(&mut g);
    act(&mut g, Action::Discard { card: safe });
    settle(&mut g);
    assert!(g.keywords(second).contains(Keywords::FLYING));
    step(&mut g, Step::End);
    choose_target(&mut g, Target::Card(interloper));
    settle(&mut g);
    assert_eq!(g.counter_count(interloper, CounterKind::PlusOne), 1);
    assert_eq!(g.counter_count(thief, CounterKind::PlusOne), 0);
    assert!(g.keywords(interloper).contains(Keywords::FLYING));
    g.state.active = p.other();
    let giant = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    attack(&mut g, &[giant]);
    pair(&mut g);
    reject(
        &mut g,
        Action::Block {
            blocker: interloper,
            attacker: giant,
        },
    );
}
