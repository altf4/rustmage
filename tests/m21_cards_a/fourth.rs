use super::*;
use crate::support::*;

#[test]
fn discontinuity_costs_one_and_blue_on_own_turn_and_exiles_the_whole_stack() {
    let player = Player::P0;
    let mut game = scenario(player);
    let shock = put(&mut game, player, "Shock", Zone::Hand);
    let spell = candidate(&mut game, player, "Discontinuity", Zone::Hand);
    cast(&mut game, shock, Some(Target::Player(player.other())));
    assert!(game.state.stack.len() == 1);
    let low_cost = [0, 1, 0, 0, 0, 1];
    game.state.players[player.index()].mana = low_cost;
    act(&mut game, Action::AnnounceCast { card: spell });
    let domain = game.mana_payment_domain().unwrap();
    assert_eq!(domain.required, [0, 1, 0, 0, 0, 0]);
    assert_eq!(domain.generic, 1);
    act(&mut game, Action::PayCosts { payment: low_cost });
    settle(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Exile);
    assert_eq!(game.object_view(shock).zone, Zone::Exile);
    assert_eq!(
        game.state.players[player.other().index()].life,
        STARTING_LIFE
    );
    assert_ne!(game.state.step, Step::Main1);

    let mut other_turn = scenario(player.other());
    let spell = candidate(&mut other_turn, player, "Discontinuity", Zone::Hand);
    act(&mut other_turn, Action::Pass);
    other_turn.state.players[player.index()].mana = low_cost;
    reject(&mut other_turn, Action::AnnounceCast { card: spell });
    other_turn.state.players[player.index()].mana = [0, 3, 0, 0, 0, 3];
    act(&mut other_turn, Action::AnnounceCast { card: spell });
    let domain = other_turn.mana_payment_domain().unwrap();
    assert_eq!(domain.required, [0, 3, 0, 0, 0, 0]);
    assert_eq!(domain.generic, 3);
}

#[test]
fn discontinuitys_spell_exiles_trigger_the_active_familiar_during_cleanup() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let ours = put(
        &mut game,
        player,
        "Stonebinder's Familiar",
        Zone::Battlefield,
    );
    let theirs = put(
        &mut game,
        opponent,
        "Stonebinder's Familiar",
        Zone::Battlefield,
    );
    let shock = put(&mut game, player, "Shock", Zone::Hand);
    let end = candidate(&mut game, player, "Discontinuity", Zone::Hand);
    let hand = ["Island"; 8].map(|name| put(&mut game, player, name, Zone::Hand));
    let turn = game.state.turn;

    cast(&mut game, shock, Some(Target::Player(opponent)));
    cast(&mut game, end, None);
    pass_pair(&mut game);

    assert_eq!(game.state.step, Step::Cleanup);
    assert_eq!(game.state.pending, Pending::Discard);
    assert!(game.state.stack.is_empty());
    for card in [shock, end] {
        assert_eq!(game.object_view(card).zone, Zone::Exile);
    }

    let discard = Action::Discard { card: hand[0] };
    let snapshot = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == discard)
        .unwrap();
    let mut branch = game.clone();
    branch.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, discard.clone());
    assert_eq!(game.snapshot(), branch.snapshot());
    branch.restore(&snapshot).unwrap();
    act(&mut branch, discard);
    assert_eq!(game.snapshot(), branch.snapshot());

    assert_eq!(game.state.step, Step::Cleanup);
    assert_eq!(game.state.stack.len(), 1);
    let trigger = game.state.stack.last().unwrap();
    assert_eq!(trigger.source.unwrap().object, game.object_ref(ours));
    settle(&mut game);
    assert_eq!(game.state.turn, turn);
    assert_eq!(game.counter_count(ours, CounterKind::PlusOne), 1);
    assert_eq!(game.counter_count(theirs, CounterKind::PlusOne), 0);
    assert_eq!(game.state.players[opponent.index()].life, STARTING_LIFE);
    pass_pair(&mut game);
    assert_eq!(game.state.turn, turn + 1);
    assert_eq!(game.state.active, opponent);
}

#[test]
fn discontinuity_requeues_a_persisting_state_trigger_in_the_same_turns_cleanup() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let lives = put(&mut game, opponent, "Nine Lives", Zone::Battlefield);
    game.add_counter(lives, CounterKind::Incarnation, 8);
    let shock = put(&mut game, player, "Shock", Zone::Hand);
    let end = candidate(&mut game, player, "Discontinuity", Zone::Hand);
    let turn = game.state.turn;

    cast(&mut game, shock, Some(Target::Player(opponent)));
    pass_pair(&mut game);
    let old_trigger = game.state.stack.last().unwrap();
    assert_eq!(old_trigger.source.unwrap().object, game.object_ref(lives));
    let old_id = old_trigger.id;
    assert_eq!(game.counter_count(lives, CounterKind::Incarnation), 9);

    cast(&mut game, end, None);
    pass_pair(&mut game);
    assert_eq!(game.state.turn, turn);
    assert_eq!(game.state.step, Step::Cleanup);
    assert_eq!(game.object_view(end).zone, Zone::Exile);
    assert_eq!(game.state.stack.len(), 1);
    let new_trigger = game.state.stack.last().unwrap();
    assert_ne!(new_trigger.id, old_id);
    assert_eq!(new_trigger.source.unwrap().object, game.object_ref(lives));

    settle(&mut game);
    assert_eq!(game.object_view(lives).zone, Zone::Exile);
    assert_eq!(game.outcome(), Some(Outcome::Winner(player)));
}

#[test]
fn carrion_grub_mills_four_and_uses_the_live_greatest_graveyard_power() {
    let player = Player::P0;
    let mut game = scenario(player);
    let grub = candidate(&mut game, player, "Carrion Grub", Zone::Hand);
    let high = candidate(&mut game, player, "Colossal Dreadmaw", Zone::Library);
    let lower = put(&mut game, player, "Hill Giant", Zone::Library);
    let forest = put(&mut game, player, "Forest", Zone::Library);
    let shock = put(&mut game, player, "Shock", Zone::Library);
    put(
        &mut game,
        player.other(),
        "Colossal Dreadmaw",
        Zone::Graveyard,
    );
    cast(&mut game, grub, None);
    pass_pair(&mut game);
    assert_eq!(stats(&game, grub), (0, 5));
    settle(&mut game);
    for card in [high, lower, forest, shock] {
        assert_eq!(game.object_view(card).zone, Zone::Graveyard);
    }
    assert_eq!(stats(&game, grub), (6, 5));
    game.move_object(high, Zone::Exile);
    assert_eq!(stats(&game, grub), (3, 5));
}

#[test]
fn crypt_lurker_only_draws_after_sacrificing_or_discarding_an_eligible_creature() {
    let player = Player::P0;
    let mut game = scenario(player);
    let creature = put(&mut game, player, "Bear Cub", Zone::Hand);
    let land = put(&mut game, player, "Forest", Zone::Hand);
    let opponent = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let top = put(&mut game, player, "Island", Zone::Library);
    let lurker = candidate(&mut game, player, "Crypt Lurker", Zone::Hand);
    cast(&mut game, lurker, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    assert!(game.observe(player.other()).effect_choice.is_none());
    reject(&mut game, Action::Discard { card: land });
    let invalid = Action::Sacrifice {
        object: game.object_ref(opponent),
    };
    reject(&mut game, invalid);
    for (payment, moved) in [
        (Action::Discard { card: creature }, Some(creature)),
        (
            Action::Sacrifice {
                object: game.object_ref(lurker),
            },
            Some(lurker),
        ),
        (Action::DeclineEffectPayment, None),
    ] {
        let mut branch = game.clone();
        act(&mut branch, payment);
        settle(&mut branch);
        if let Some(card) = moved {
            assert_eq!(branch.object_view(card).zone, Zone::Graveyard);
        }
        assert_eq!(
            branch.object_view(top).zone,
            if moved.is_some() {
                Zone::Hand
            } else {
                Zone::Library
            }
        );
    }
}

#[test]
fn brash_taunter_fights_another_creature_and_returns_the_actual_damage_to_an_opponent() {
    let player = Player::P0;
    let mut game = scenario(player);
    let taunter = candidate(&mut game, player, "Brash Taunter", Zone::Battlefield);
    let other = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    act(&mut game, announce_activation(taunter, 0));
    reject(&mut game, target(taunter));
    act(&mut game, target(other));
    finish_announcement(&mut game);
    assert!(game.object_view(taunter).tapped);
    pass_pair(&mut game);
    assert_eq!(game.object_view(taunter).zone, Zone::Battlefield);
    assert_eq!(game.object_view(taunter).damage, 3);
    assert_eq!(game.object_view(other).damage, 1);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(player),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(player.other()),
        },
    );
    finish_announcement(&mut game);
    game.move_object(taunter, Zone::Exile);
    settle(&mut game);
    assert_eq!(
        game.state.players[player.other().index()].life,
        STARTING_LIFE - 3
    );
}

#[test]
fn the_chandra_elementals_distinguish_cost_history_and_actual_controlled_noncombat_damage() {
    let player = Player::P0;
    let other = player.other();
    let mut game = scenario(player);
    let pyreling = candidate(&mut game, player, "Chandra's Pyreling", Zone::Battlefield);
    let incinerator = candidate(&mut game, player, "Chandra's Incinerator", Zone::Hand);
    let own = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let foreign = put(&mut game, other, "Hill Giant", Zone::Battlefield);
    let make_event = |g: &Game, source, combat, amount| DamageEvent {
        source: g.damage_source(source),
        target: Target::Player(other),
        amount,
        combat,
        preventable: true,
    };
    let events = [
        make_event(&game, own, true, 1),
        make_event(&game, foreign, false, 3),
    ];
    game.apply_damage_batch(&events);
    game.advance_replacements(true);
    game.prepare_triggers();
    assert_eq!(stats(&game, pyreling), (1, 3));
    assert!(game.state.stack.is_empty());
    game.state.players[player.index()].mana = [0, 0, 0, 1, 0, 2];
    act(&mut game, Action::AnnounceCast { card: incinerator });
    assert_eq!(game.mana_payment_domain().unwrap().generic, 2);
    pay(&mut game);
    settle(&mut game);
    assert!(game.keywords(incinerator).contains(Keywords::TRAMPLE));

    let event = make_event(&game, own, false, 2);
    game.apply_damage_batch(&[event]);
    game.advance_replacements(true);
    game.prepare_triggers();
    for _ in 0..4 {
        if game.legal_actions().contains(&target(foreign)) {
            break;
        }
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    reject(&mut game, target(own));
    act(&mut game, target(foreign));
    finish_announcement(&mut game);
    advance_to(&mut game, |g| {
        g.state.stack.is_empty()
            && g.state.resolving.is_none()
            && g.state.pending == Pending::Priority
    });
    assert_eq!(game.object_view(foreign).damage, 2);
    assert_eq!(stats(&game, pyreling), (2, 3));
    assert!(game.keywords(pyreling).contains(Keywords::DOUBLE_STRIKE));
}

#[test]
fn snoop_reveals_all_top_cards_but_only_casts_and_borrows_from_goblins() {
    let player = Player::P0;
    let mut game = scenario(player);
    let foreign_creature = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let after = put(&mut game, player, "Island", Zone::Library);
    let donor = put(&mut game, player, "Fanatical Firebrand", Zone::Library);
    let snoop = candidate(&mut game, player, "Conspicuous Snoop", Zone::Battlefield);
    let source = game.object_ref(snoop);
    for viewer in [player, player.other()] {
        let seen = game.observe(viewer).known_library_top[player.index()].unwrap();
        assert_eq!(seen.card, game.object_view(donor).card);
        assert_eq!(
            seen.object,
            if viewer == player {
                game.object_ref(donor)
            } else {
                RevealedLibraryCard::FACE_ONLY
            }
        );
    }
    let mut borrowed = game.clone();
    let slot = borrowed
        .observe(player)
        .inherited_abilities
        .iter()
        .find(|row| row.source == source)
        .unwrap()
        .slot;
    act(
        &mut borrowed,
        Action::AnnounceInheritedAbility {
            source,
            slot,
            counter_payment: Counters::default(),
        },
    );
    act(&mut borrowed, target(foreign_creature));
    finish_announcement(&mut borrowed);
    assert_eq!(borrowed.object_view(snoop).zone, Zone::Graveyard);
    assert_eq!(borrowed.object_view(donor).zone, Zone::Library);
    settle(&mut borrowed);
    assert_eq!(borrowed.object_view(foreign_creature).damage, 1);

    act(&mut game, Action::AnnounceCast { card: donor });
    finish_announcement(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(donor).zone, Zone::Battlefield);
    let seen = game.observe(player.other()).known_library_top[player.index()].unwrap();
    assert_eq!(
        (seen.object, seen.card),
        (RevealedLibraryCard::FACE_ONLY, game.object_view(after).card)
    );
    assert!(
        game.observe(player)
            .inherited_abilities
            .iter()
            .all(|entry| entry.source != source)
    );
}

#[test]
fn destructive_tampering_destroys_artifacts_or_blocks_all_ground_blockers_including_late_ones() {
    let player = Player::P0;
    let other = player.other();
    let mut game = scenario(player);
    let bear = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let prism = put(&mut game, other, "Prophetic Prism", Zone::Battlefield);
    let spell = candidate(&mut game, player, "Destructive Tampering", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    let mut destroy = game.clone();
    act(&mut destroy, Action::ChooseMode { mode: 0 });
    reject(&mut destroy, target(bear));
    act(&mut destroy, target(prism));
    finish_announcement(&mut destroy);
    settle(&mut destroy);
    assert_eq!(destroy.object_view(prism).zone, Zone::Graveyard);

    act(&mut game, Action::ChooseMode { mode: 1 });
    finish_announcement(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(prism).zone, Zone::Battlefield);
    let grounded = put(&mut game, other, "Bear Cub", Zone::Battlefield);
    let flyer = put(&mut game, other, "Healer's Hawk", Zone::Battlefield);
    advance_to(&mut game, |g| g.state.pending == Pending::Attackers);
    act(&mut game, Action::Attack { card: bear });
    act(&mut game, Action::FinishAttackers);
    advance_to(&mut game, |g| g.state.pending == Pending::Blockers);
    reject(
        &mut game,
        Action::Block {
            blocker: grounded,
            attacker: bear,
        },
    );
    act(
        &mut game,
        Action::Block {
            blocker: flyer,
            attacker: bear,
        },
    );
}

#[test]
fn double_vision_copies_only_the_first_instant_or_sorcery_and_the_copy_can_retarget() {
    let player = Player::P0;
    let mut game = scenario(player);
    candidate(&mut game, player, "Double Vision", Zone::Battlefield);
    let nonspell = put(&mut game, player, "Bear Cub", Zone::Hand);
    cast(&mut game, nonspell, None);
    settle(&mut game);
    let first = put(&mut game, player, "Shock", Zone::Hand);
    let second = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, first, Some(Target::Player(player.other())));
    assert_eq!(game.state.stack.len(), 2);
    pass_pair(&mut game);
    assert!(game.observe(player).retarget.unwrap().item.is_copy);
    act(
        &mut game,
        Action::SetStackTarget {
            index: 0,
            target: Target::Player(player),
        },
    );
    act(&mut game, Action::FinishStackTargets);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, STARTING_LIFE - 2);
    assert_eq!(
        game.state.players[player.other().index()].life,
        STARTING_LIFE - 2
    );
    cast(&mut game, second, Some(Target::Player(player.other())));
    assert_eq!(game.state.stack.len(), 1);
    settle(&mut game);
    assert_eq!(
        game.state.players[player.other().index()].life,
        STARTING_LIFE - 4
    );
}

#[test]
fn gargaroth_chooses_one_of_three_outcomes_on_attack_and_also_triggers_when_blocking() {
    let player = Player::P0;
    let mut game = scenario(player);
    let gargaroth = candidate(&mut game, player, "Elder Gargaroth", Zone::Battlefield);
    let drawn = put(&mut game, player, "Forest", Zone::Library);
    assert_eq!(stats(&game, gargaroth), (6, 6));
    assert!(
        game.keywords(gargaroth).contains(
            Keywords::REACH
                .union(Keywords::VIGILANCE)
                .union(Keywords::TRAMPLE)
        )
    );
    advance_to(&mut game, |g| g.state.pending == Pending::Attackers);
    act(&mut game, Action::Attack { card: gargaroth });
    act(&mut game, Action::FinishAttackers);
    assert!(!game.object_view(gargaroth).tapped);
    let count = game.state.objects.len();
    for mode in 0..3 {
        let mut branch = game.clone();
        act(&mut branch, Action::ChooseMode { mode });
        settle(&mut branch);
        assert_eq!(
            branch.state.players[player.index()].life,
            STARTING_LIFE + if mode == 1 { 3 } else { 0 }
        );
        assert_eq!(
            branch.object_view(drawn).zone,
            if mode == 2 { Zone::Hand } else { Zone::Library }
        );
        assert_eq!(branch.state.objects.len(), count + usize::from(mode == 0));
        if mode == 0 {
            let beast = branch.object_view(count as CardId);
            assert!(beast.is_token() && beast.has_subtype("Beast"));
            assert_eq!((beast.power, beast.toughness, beast.colors), (3, 3, 16));
        }
    }

    let mut defending = scenario(player.other());
    let gargaroth = candidate(&mut defending, player, "Elder Gargaroth", Zone::Battlefield);
    let flyer = put(
        &mut defending,
        player.other(),
        "Healer's Hawk",
        Zone::Battlefield,
    );
    advance_to(&mut defending, |g| g.state.pending == Pending::Attackers);
    act(&mut defending, Action::Attack { card: flyer });
    act(&mut defending, Action::FinishAttackers);
    advance_to(&mut defending, |g| g.state.pending == Pending::Blockers);
    act(
        &mut defending,
        Action::Block {
            blocker: gargaroth,
            attacker: flyer,
        },
    );
    act(&mut defending, Action::FinishBlockers);
    act(&mut defending, Action::ChooseMode { mode: 1 });
    settle(&mut defending);
    assert_eq!(
        defending.state.players[player.index()].life,
        STARTING_LIFE + 3
    );
}

#[test]
fn conclave_mentor_adds_one_even_for_an_opposing_players_counters_and_remembers_death_power() {
    let player = Player::P0;
    let other = player.other();
    let mut game = scenario(other);
    let mentor = candidate(&mut game, player, "Conclave Mentor", Zone::Battlefield);
    let body = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let hostile = put(&mut game, other, "Bear Cub", Zone::Battlefield);
    let aura = candidate(&mut game, other, "Basri's Aegis", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: aura });
    for card in [mentor, hostile] {
        act(&mut game, target(card));
    }
    finish_announcement(&mut game);
    pass_pair(&mut game);
    assert_eq!(game.counter_count(mentor, CounterKind::PlusOne), 2);
    assert_eq!(game.counter_count(hostile, CounterKind::PlusOne), 1);
    assert_eq!(game.counter_count(body, CounterKind::PlusOne), 0);
    act(
        &mut game,
        Action::ChooseSearchZones {
            library: false,
            graveyard: false,
        },
    );
    act(&mut game, Action::FinishSearch);
    settle(&mut game);
    game.move_object(mentor, Zone::Graveyard);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, STARTING_LIFE + 4);
}

#[test]
fn warmonger_only_boosts_after_a_different_controlled_creature_is_sacrificed() {
    let player = Player::P0;
    let mut game = scenario(player);
    let warmonger = candidate(&mut game, player, "Dire Fleet Warmonger", Zone::Battlefield);
    let body = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let foreign = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    put(
        &mut game,
        player.other(),
        "Yasharn, Implacable Earth",
        Zone::Battlefield,
    );
    pass_pair(&mut game);
    pass_pair(&mut game);
    for card in [warmonger, foreign] {
        let action = Action::Sacrifice {
            object: game.object_ref(card),
        };
        reject(&mut game, action);
    }
    let mut declined = game.clone();
    act(&mut declined, Action::DeclineEffectPayment);
    settle(&mut declined);
    assert_eq!(stats(&declined, warmonger), (3, 3));
    let action = Action::Sacrifice {
        object: game.object_ref(body),
    };
    act(&mut game, action);
    settle(&mut game);
    assert_eq!(game.object_view(body).zone, Zone::Graveyard);
    assert_eq!(stats(&game, warmonger), (5, 5));
    assert!(game.keywords(warmonger).contains(Keywords::TRAMPLE));
}

#[test]
fn overload_freezes_the_weirds_size_before_returning_a_spell_and_exiles_itself() {
    let player = Player::P0;
    let mut game = scenario(player);
    let instant = put(&mut game, player, "Shock", Zone::Graveyard);
    let sorcery = put(&mut game, player, "Divination", Zone::Graveyard);
    let creature = put(&mut game, player, "Bear Cub", Zone::Graveyard);
    let foreign = put(&mut game, player.other(), "Shock", Zone::Graveyard);
    let spell = candidate(&mut game, player, "Experimental Overload", Zone::Hand);
    let token = game.state.objects.len() as CardId;
    cast(&mut game, spell, None);
    pass_pair(&mut game);
    assert_eq!(stats(&game, token), (2, 2));
    for card in [creature, foreign] {
        let action = Action::SelectGraveyardReturn {
            object: game.object_ref(card),
        };
        reject(&mut game, action);
    }
    let choose = Action::SelectGraveyardReturn {
        object: game.object_ref(instant),
    };
    act(&mut game, choose);
    if game
        .legal_actions()
        .contains(&Action::FinishGraveyardReturn)
    {
        act(&mut game, Action::FinishGraveyardReturn);
    }
    settle(&mut game);
    assert_eq!(game.object_view(instant).zone, Zone::Hand);
    assert_eq!(game.object_view(sorcery).zone, Zone::Graveyard);
    assert_eq!(game.object_view(spell).zone, Zone::Exile);
    let weird = game.object_view(token);
    assert!(weird.is_token() && weird.has_subtype("Weird"));
    assert_eq!((weird.power, weird.toughness, weird.colors), (2, 2, 10));
}

#[test]
fn orrery_produces_five_colorless_pays_real_colored_costs_and_draws_by_distinct_colors() {
    let player = Player::P0;
    let mut game = scenario(player);
    let orrery = candidate(&mut game, player, "Chromatic Orrery", Zone::Battlefield);
    candidate(&mut game, player, "Alpine Houndmaster", Zone::Battlefield);
    candidate(&mut game, player, "Caged Zombie", Zone::Battlefield);
    put(&mut game, player, "Goblin Piker", Zone::Battlefield);
    put(
        &mut game,
        player.other(),
        "Llanowar Elves",
        Zone::Battlefield,
    );
    let victim = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let bounce = put(&mut game, player, "Unsummon", Zone::Hand);
    let three =
        ["Forest", "Island", "Plains"].map(|name| put(&mut game, player, name, Zone::Library));
    let mut mana = game.clone();
    mana.state.players[player.index()].mana = [0; 6];
    choose(
        &mut mana,
        |a| matches!(a, Action::ActivateMana { card, ability: 0, .. } if *card == orrery),
    );
    assert_eq!(mana.state.players[player.index()].mana, [0, 0, 0, 0, 0, 5]);
    cast(&mut mana, bounce, Some(Target::Card(victim)));
    settle(&mut mana);
    assert_eq!(mana.object_view(victim).zone, Zone::Hand);
    assert_eq!(mana.state.players[player.index()].mana[5], 4);
    reject(&mut mana, announce_activation(orrery, 1));

    game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 5];
    act(&mut game, announce_activation(orrery, 1));
    finish_announcement(&mut game);
    assert!(game.object_view(orrery).tapped);
    settle(&mut game);
    for card in three {
        assert_eq!(game.object_view(card).zone, Zone::Hand);
    }
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 3);
}

#[test]
fn animal_sanctuary_produces_colorless_or_counters_an_opposing_member_of_an_allowed_type() {
    let player = Player::P0;
    let mut game = scenario(player);
    let land = candidate(&mut game, player, "Animal Sanctuary", Zone::Hand);
    let bear = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let dog = candidate(
        &mut game,
        player.other(),
        "Alpine Watchdog",
        Zone::Battlefield,
    );
    act(&mut game, Action::PlayLand { card: land });
    let mut mana = game.clone();
    let before = mana.state.players[player.index()].mana[5];
    choose(
        &mut mana,
        |a| matches!(a, Action::ActivateMana { card, ability: 0, .. } if *card == land),
    );
    assert_eq!(mana.state.players[player.index()].mana[5], before + 1);
    assert!(mana.object_view(land).tapped);
    act(&mut game, announce_activation(land, 1));
    reject(&mut game, target(bear));
    act(&mut game, target(dog));
    finish_announcement(&mut game);
    assert!(game.object_view(land).tapped);
    settle(&mut game);
    assert_eq!(game.counter_count(dog, CounterKind::PlusOne), 1);
}
