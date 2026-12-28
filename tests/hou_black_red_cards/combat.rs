use super::*;

fn activate(game: &mut Game, card: CardId, ability: u16) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
}

fn attacking(game: &mut Game, attacker: CardId) {
    combat(game);
    act(game, Action::Attack { card: attacker });
    act(game, Action::FinishAttackers);
}

fn target(game: &mut Game, card: CardId) {
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(card),
        },
    );
}

fn token_copy(game: &Game, source: CardId) -> ObjectView {
    let name = game.object_view(source).card;
    game.observe(P)
        .objects
        .into_iter()
        .find(|view| view.is_token() && view.zone == Zone::Battlefield && view.card == name)
        .unwrap()
}

#[test]
fn afflict_bodies_trigger_once_per_attack_even_when_blocked_twice() {
    for (name, loss) in [
        ("Khenra Eternal", 1),
        ("Frontline Devastator", 2),
        ("Manticore Eternal", 3),
        ("Merciless Eternal", 2),
        ("Ammit Eternal", 3),
        ("Neheb, the Eternal", 3),
    ] {
        let mut game = scenario(P);
        let attacker = put(&mut game, P, name, Zone::Battlefield);
        let blockers = [(); 2].map(|()| put(&mut game, Q, "Grizzly Bears", Zone::Battlefield));
        combat(&mut game);
        if name == "Manticore Eternal" {
            reject(&mut game, Action::FinishAttackers);
        }
        act(&mut game, Action::Attack { card: attacker });
        act(&mut game, Action::FinishAttackers);
        pass_pair(&mut game);
        for blocker in blockers {
            act(&mut game, Action::Block { blocker, attacker });
        }
        act(&mut game, Action::FinishBlockers);
        assert_eq!(game.state.stack.len(), 1, "{name}");
        assert_eq!(game.state.players[Q.index()].life, 20, "{name}");
        settle(&mut game);
        assert_eq!(game.state.players[Q.index()].life, 20 - loss, "{name}");
    }
    let mut game = scenario(P);
    let source = put(&mut game, P, "Frontline Devastator", Zone::Battlefield);
    for _ in 0..2 {
        activate(&mut game, source, 0);
        pay(&mut game);
    }
    settle(&mut game);
    assert_eq!(stats(&game, source), (5, 3));
    next_turn(&mut game);
    assert_eq!(stats(&game, source), (3, 3));
}

#[test]
fn horde_grants_indestructible_only_to_an_attacking_zombie() {
    let mut game = scenario(Q);
    let horde = put(&mut game, P, "Accursed Horde", Zone::Battlefield);
    let zombie = put(&mut game, Q, "Diregraf Ghoul", Zone::Battlefield);
    let idle = put(&mut game, Q, "Diregraf Ghoul", Zone::Battlefield);
    let non_zombie = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let shock = put(&mut game, Q, "Shock", Zone::Hand);
    let lands = ["Swamp", "Island"].map(|name| put(&mut game, P, name, Zone::Battlefield));
    let mountain = put(&mut game, Q, "Mountain", Zone::Battlefield);
    combat(&mut game);
    for card in [zombie, non_zombie] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    act(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(P));
    for card in lands {
        act(&mut game, Action::TapMana { card });
    }
    activate(&mut game, horde, 0);
    for card in [idle, non_zombie] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    target(&mut game, zombie);
    pay(&mut game);
    settle(&mut game);
    assert!(
        game.object_view(zombie)
            .keywords
            .contains(Keywords::INDESTRUCTIBLE)
    );
    if game.actor() == Some(P) {
        act(&mut game, Action::Pass);
    }
    act(&mut game, Action::TapMana { card: mountain });
    cast(&mut game, shock, Some(Target::Card(zombie)));
    settle(&mut game);
    assert!(game.on_battlefield(zombie));
    next_turn(&mut game);
    assert!(
        !game
            .object_view(zombie)
            .keywords
            .contains(Keywords::INDESTRUCTIBLE)
    );
}

#[test]
fn ammit_counts_opponent_spells_and_only_player_combat_damage_removes_counters() {
    let mut game = scenario(P);
    let ammit = put(&mut game, P, "Ammit Eternal", Zone::Battlefield);
    let own = put(&mut game, P, "Shock", Zone::Hand);
    let sink = put(&mut game, P, "Colossal Dreadmaw", Zone::Battlefield);
    let theirs = put(&mut game, Q, "Shock", Zone::Hand);
    cast(&mut game, own, Some(Target::Card(sink)));
    act(&mut game, Action::Pass);
    cast(&mut game, theirs, Some(Target::Player(P)));
    assert_eq!(game.state.stack.len(), 3);
    act(&mut game, Action::Pass);
    // Countering the committed opposing spell leaves the cast trigger intact.
    let counter = put(&mut game, P, "Counterspell", Zone::Hand);
    cast(&mut game, counter, Some(Target::Spell(theirs)));
    settle(&mut game);
    assert_eq!(game.counter_count(ammit, CounterKind::MinusOne), 1);
    game.add_counter(ammit, CounterKind::Stun, 1);
    attacking(&mut game, ammit);
    pass_pair(&mut game);
    act(&mut game, Action::FinishBlockers);
    pass_pair(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 16);
    assert_eq!(game.counter_count(ammit, CounterKind::MinusOne), 0);
    assert_eq!(game.counter_count(ammit, CounterKind::Stun), 1);
}

#[test]
fn paid_red_and_black_discard_pumps_expire_after_combat() {
    for (name, base, expected) in [
        ("Burning-Fist Minotaur", (2, 1), (4, 1)),
        ("Merciless Eternal", (2, 2), (4, 4)),
    ] {
        let mut game = scenario(P);
        let body = put(&mut game, P, name, Zone::Battlefield);
        assert_eq!(stats(&game, body), base);
        if name == "Burning-Fist Minotaur" {
            assert!(
                game.object_view(body)
                    .keywords
                    .contains(Keywords::FIRST_STRIKE)
            );
        }
        reject(
            &mut game,
            Action::AnnounceActivate {
                card: body,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        let discard = put(&mut game, P, "Mountain", Zone::Hand);
        activate(&mut game, body, 0);
        let object = game.object_ref(discard);
        act(&mut game, Action::ChooseAdditionalCost { object });
        pay(&mut game);
        assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
        settle(&mut game);
        assert_eq!(stats(&game, body), expected);
        next_turn(&mut game);
        assert_eq!(stats(&game, body), base);
    }
}

#[test]
fn dreamstealer_discards_actual_player_damage_and_eternalizes_as_a_black_zombie() {
    let mut game = scenario(P);
    let original = put(&mut game, P, "Dreamstealer", Zone::Graveyard);
    activate(&mut game, original, 0);
    pay(&mut game);
    assert_eq!(game.object_view(original).zone, Zone::Exile);
    settle(&mut game);
    let copy = token_copy(&game, original);
    assert_eq!(copy.colors, 4);
    assert!(copy.has_subtype("Zombie") && copy.has_subtype("Human") && copy.has_subtype("Wizard"));
    assert!(copy.keywords.contains(Keywords::MENACE));
    assert_eq!(stats(&game, copy.id), (4, 4));
    assert_eq!(game.object_mana_value(copy.id), 0);
    // Make the created creature eligible to attack in a later turn.
    next_turn(&mut game);
    next_turn(&mut game);
    let cards = ["Shock", "Island", "Mountain", "Forest", "Grizzly Bears"]
        .map(|name| put(&mut game, Q, name, Zone::Hand));
    attacking(&mut game, copy.id);
    pass_pair(&mut game);
    act(&mut game, Action::FinishBlockers);
    pass_pair(&mut game);
    pass_pair(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 16);
    for &card in &cards[..4] {
        act(&mut game, Action::Discard { card });
    }
    for &card in &cards[..4] {
        assert_eq!(game.object_view(card).zone, Zone::Graveyard);
    }
    assert_eq!(game.object_view(cards[4]).zone, Zone::Hand);
}

#[test]
fn earthshaker_uses_live_source_power_and_eternalized_power_for_its_target() {
    for eternal in [false, true] {
        let mut game = scenario(P);
        let original = put(
            &mut game,
            P,
            "Earthshaker Khenra",
            if eternal { Zone::Graveyard } else { Zone::Hand },
        );
        let small = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
        let large = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
        if eternal {
            activate(&mut game, original, 0);
            pay(&mut game);
        } else {
            cast(&mut game, original, None);
        }
        pass_pair(&mut game);
        let source = if eternal {
            let copy = token_copy(&game, original);
            assert_eq!(stats(&game, copy.id), (4, 4));
            assert_eq!(copy.colors, 4);
            assert!(copy.has_subtype("Zombie") && copy.has_subtype("Jackal"));
            copy.id
        } else {
            reject(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(large),
                },
            );
            original
        };
        assert!(game.object_view(source).keywords.contains(Keywords::HASTE));
        let barred = if eternal { large } else { small };
        target(&mut game, barred);
        settle(&mut game);
        attacking(&mut game, source);
        pass_pair(&mut game);
        reject(
            &mut game,
            Action::Block {
                blocker: barred,
                attacker: source,
            },
        );
        let allowed = if eternal { small } else { large };
        act(
            &mut game,
            Action::Block {
                blocker: allowed,
                attacker: source,
            },
        );
    }
}

#[test]
fn paincaster_exerts_only_for_creature_damage_and_skips_one_untap() {
    for ability in [0, 1] {
        let mut game = scenario(P);
        let source = put(&mut game, P, "Fervent Paincaster", Zone::Battlefield);
        let creature = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
        let player = Target::Player(Q);
        let creature_target = Target::Card(creature);
        let (legal, illegal) = if ability == 0 {
            (player, creature_target)
        } else {
            (creature_target, player)
        };
        activate(&mut game, source, ability);
        reject(&mut game, Action::ChooseTarget { target: illegal });
        act(&mut game, Action::ChooseTarget { target: legal });
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(creature).damage, i128::from(ability));
        assert_eq!(
            game.state.players[Q.index()].life,
            if ability == 0 { 19 } else { 20 }
        );
        next_turn(&mut game);
        next_turn(&mut game);
        assert_eq!(game.object_view(source).tapped, ability == 1);
        next_turn(&mut game);
        next_turn(&mut game);
        assert!(!game.object_view(source).tapped);
    }
}

#[test]
fn scrapper_exert_is_optional_and_pumps_through_combat() {
    for exert in [false, true] {
        let mut game = scenario(P);
        let source = put(&mut game, P, "Khenra Scrapper", Zone::Battlefield);
        assert!(game.object_view(source).keywords.contains(Keywords::MENACE));
        attacking(&mut game, source);
        act(&mut game, Action::ChooseAttackExert { exert });
        settle(&mut game);
        assert_eq!(stats(&game, source), (if exert { 4 } else { 2 }, 3));
        next_turn(&mut game);
        assert_eq!(stats(&game, source), (2, 3));
        next_turn(&mut game);
        assert_eq!(game.object_view(source).tapped, exert);
    }
}

#[test]
fn boneslasher_needs_another_controlled_zombie_to_block() {
    let mut game = scenario(P);
    let attacker = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let blocker = put(&mut game, Q, "Marauding Boneslasher", Zone::Battlefield);
    let foreign = put(&mut game, P, "Diregraf Ghoul", Zone::Battlefield);
    attacking(&mut game, attacker);
    pass_pair(&mut game);
    let action = Action::Block { blocker, attacker };
    reject(&mut game, action.clone());
    let object = game.object_ref(foreign);
    game.change_controller(object, Q);
    act(&mut game, action);
}

#[test]
fn neheb_counts_gross_life_loss_when_each_postcombat_main_trigger_resolves() {
    let mut game = scenario(P);
    put(&mut game, P, "Neheb, the Eternal", Zone::Battlefield);
    let shock = put(&mut game, P, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Player(Q)));
    settle(&mut game);
    game.gain_life(Q, 2);
    game.state.players[P.index()].mana[3] = 0;
    game.begin_step(Step::Main1);
    game.prepare_triggers();
    assert!(game.state.stack.is_empty());
    for expected in [3, 6] {
        game.begin_step(Step::Main2);
        game.give_priority();
        game.prepare_triggers();
        assert_eq!(game.state.stack.len(), 1);
        if expected == 3 {
            game.lose_life(Q, 1);
        }
        settle(&mut game);
        assert_eq!(game.state.players[P.index()].mana[3], expected);
    }
}

#[test]
fn wildfire_casts_a_hand_spell_before_damage_or_triggers_afflict_if_blocked() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Wildfire Eternal", Zone::Battlefield);
    let blocker = put(&mut game, Q, "Pillarfield Ox", Zone::Battlefield);
    let spell = put(&mut game, P, "Tormenting Voice", Zone::Hand);
    let discard = put(&mut game, P, "Island", Zone::Hand);
    let foreign = put(&mut game, Q, "Shock", Zone::Hand);
    attacking(&mut game, source);
    pass_pair(&mut game);
    let mut blocked = game.clone();
    act(
        &mut blocked,
        Action::Block {
            blocker,
            attacker: source,
        },
    );
    act(&mut blocked, Action::FinishBlockers);
    settle(&mut blocked);
    assert_eq!(blocked.state.players[Q.index()].life, 16);
    assert_eq!(blocked.object_view(spell).zone, Zone::Hand);
    act(&mut game, Action::FinishBlockers);
    pass_pair(&mut game);
    assert_eq!(game.state.step, Step::Blockers);
    assert!(game.observe(Q).resolution_free_casts.is_none());
    let foreign = game.object_ref(foreign);
    reject(
        &mut game,
        Action::CastFreeDuringResolution {
            object: foreign,
            face: CastFace::Normal,
        },
    );
    let object = game.object_ref(spell);
    act(
        &mut game,
        Action::CastFreeDuringResolution {
            object,
            face: CastFace::Normal,
        },
    );
    let object = game.object_ref(discard);
    act(&mut game, Action::ChooseAdditionalCost { object });
    pay(&mut game);
    if game
        .legal_actions()
        .contains(&Action::FinishResolutionCasts)
    {
        act(&mut game, Action::FinishResolutionCasts);
    }
    assert_eq!(
        game.state.stack.last().unwrap().cast.unwrap().payment,
        [0; 6]
    );
    settle(&mut game);
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 2);
    assert_eq!(game.state.players[Q.index()].life, 20);
}
