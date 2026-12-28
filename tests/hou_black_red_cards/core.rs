use super::*;

#[test]
fn imminent_doom_fixes_the_amount_when_each_spell_is_cast() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Imminent Doom", Zone::Hand);
    let damage_sink = put(&mut game, P, "Colossal Dreadmaw", Zone::Battlefield);
    cast(&mut game, source, None);
    settle(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::Doom), 1);

    for _ in 0..2 {
        let shock = put(&mut game, P, "Shock", Zone::Hand);
        cast(&mut game, shock, Some(Target::Card(damage_sink)));
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(Q),
            },
        );
        assert_eq!(game.counter_count(source, CounterKind::Doom), 1);
    }
    assert_eq!(game.state.stack.len(), 4);
    pass_pair(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 19);
    assert_eq!(game.counter_count(source, CounterKind::Doom), 2);
    settle(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 18);
    assert_eq!(game.counter_count(source, CounterKind::Doom), 3);
    assert_eq!(game.object_view(damage_sink).damage, 4);
}

#[test]
fn chaos_maw_damages_all_other_creatures() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Chaos Maw", Zone::Hand);
    let ours = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let theirs = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    cast(&mut game, source, None);
    pass_pair(&mut game);
    let before = game.object_ref(source);

    let mut reentry = game.clone();
    reentry.move_object(source, Zone::Exile);
    reentry.move_object(source, Zone::Battlefield);
    assert_ne!(reentry.object_ref(source), before);
    settle(&mut reentry);
    assert!(reentry.on_battlefield(source));
    assert_eq!(reentry.object_view(source).damage, 3);

    settle(&mut game);
    assert!(game.on_battlefield(source));
    assert_eq!(game.object_view(source).damage, 0);
    assert_eq!(game.object_view(ours).zone, Zone::Graveyard);
    assert_eq!(game.object_view(theirs).zone, Zone::Graveyard);
}

#[test]
fn venom_places_counters_then_excludes_only_the_creature_target() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Torment of Venom", Zone::Hand);
    let creature = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let anchor = game.object_ref(creature);
    game.change_controller(anchor, Q);
    let public_payment = put(&mut game, Q, "Arcane Signet", Zone::Battlefield);
    let land = put(&mut game, Q, "Island", Zone::Battlefield);
    let private_payment = put(&mut game, Q, "Shock", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(creature)));
    pass_pair(&mut game);

    assert_eq!(game.actor(), Some(Q));
    assert!(game.observe(P).effect_choice.is_none());
    assert!(game.on_battlefield(creature));
    assert_eq!(game.counter_count(creature, CounterKind::MinusOne), 3);
    reject(&mut game, Action::Sacrifice { object: anchor });
    let land = game.object_ref(land);
    reject(&mut game, Action::Sacrifice { object: land });

    let private_action = Action::Discard {
        card: private_payment,
    };
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == private_action)
        .unwrap();
    let revision = game.revision();
    let snapshot = game.snapshot();
    let mut private = game.clone();
    private.apply_index(Q, revision, index).unwrap();
    assert_eq!(private.object_view(private_payment).zone, Zone::Graveyard);
    assert_eq!(private.object_view(creature).zone, Zone::Graveyard);
    assert_eq!(private.state.players[Q.index()].life, 20);
    private.restore(&snapshot).unwrap();
    act(&mut private, private_action);
    assert_eq!(private.object_view(public_payment).zone, Zone::Battlefield);

    let mut decline = game.clone();
    act(&mut decline, Action::DeclineEffectPayment);
    assert_eq!(decline.state.players[Q.index()].life, 17);
    assert_eq!(decline.state.players[P.index()].life, 20);
    let object = game.object_ref(public_payment);
    act(&mut game, Action::Sacrifice { object });
    assert_eq!(game.object_view(public_payment).zone, Zone::Graveyard);
    assert_eq!(game.object_view(private_payment).zone, Zone::Hand);
    assert_eq!(game.state.players[Q.index()].life, 20);
}

#[test]
fn hour_of_glory_reveals_only_for_a_legal_god_and_exiles_equal_names() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Hour of Glory", Zone::Hand);
    let god = put(&mut game, P, "Toralf, God of Fury", Zone::Battlefield);
    let object = game.object_ref(god);
    game.change_controller(object, Q);
    let names = [(); 2].map(|()| put(&mut game, Q, "Toralf, God of Fury", Zone::Hand));
    let hidden = put(&mut game, Q, "Forest", Zone::Hand);
    let own = put(&mut game, P, "Toralf, God of Fury", Zone::Hand);
    let dead = put(&mut game, Q, "Toralf, God of Fury", Zone::Graveyard);
    let hidden_ref = game.object_ref(hidden);
    assert!(!game.observe(P).known_hand.contains(&hidden_ref));

    cast(&mut game, spell, Some(Target::Card(god)));
    let mut illegal = game.clone();
    illegal.move_object(god, Zone::Graveyard);
    settle(&mut illegal);
    assert!(!illegal.observe(P).known_hand.contains(&hidden_ref));
    assert!(
        names
            .iter()
            .all(|&id| illegal.object_view(id).zone == Zone::Hand)
    );

    settle(&mut game);
    assert_eq!(game.object_view(god).zone, Zone::Exile);
    assert!(
        names
            .iter()
            .all(|&id| game.object_view(id).zone == Zone::Exile)
    );
    assert_eq!(game.object_view(own).zone, Zone::Hand);
    assert_eq!(game.object_view(dead).zone, Zone::Graveyard);
    assert!(game.observe(P).known_hand.contains(&hidden_ref));
    assert_eq!(game.object_view(hidden).zone, Zone::Hand);

    let mut non_god = scenario(P);
    let spell = put(&mut non_god, P, "Hour of Glory", Zone::Hand);
    let target = put(&mut non_god, Q, "Grizzly Bears", Zone::Battlefield);
    let hand = put(&mut non_god, Q, "Grizzly Bears", Zone::Hand);
    let hand_ref = non_god.object_ref(hand);
    cast(&mut non_god, spell, Some(Target::Card(target)));
    settle(&mut non_god);
    assert_eq!(non_god.object_view(target).zone, Zone::Exile);
    assert_eq!(non_god.object_view(hand).zone, Zone::Hand);
    assert!(!non_god.observe(P).known_hand.contains(&hand_ref));
}

#[test]
fn hour_damages_each_creature_and_each_non_bolas_walker_once() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Hour of Devastation", Zone::Hand);
    let protected_walker = put(&mut game, P, "Nicol Bolas, Dragon-God", Zone::Battlefield);
    let animated_walker = put(&mut game, Q, "Nicol Bolas, Dragon-God", Zone::Battlefield);
    let ordinary_walker = put(&mut game, Q, "Chandra, Awakened Inferno", Zone::Battlefield);
    for walker in [protected_walker, animated_walker, ordinary_walker] {
        game.add_counter(walker, CounterKind::Loyalty, 8);
    }
    let creature = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    game.state.objects[creature as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
    let object = game.object_ref(animated_walker);
    game.change_object_form(
        object,
        AnimationSpec {
            artifact: false,
            creature_types: AnimationCreatureTypes::Unchanged,
            base: Some((6, 6)),
            keywords: Keywords::NONE,
            duration: AnimationDuration::EndOfTurn,
        },
        characteristic_layers::AnimationTypeMode::AddCreature,
    );
    assert_eq!(game.object_view(animated_walker).kinds & 65, 65);
    assert!(game.has_subtype(animated_walker, "Bolas"));

    cast(&mut game, spell, None);
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
    assert_eq!(
        game.counter_count(protected_walker, CounterKind::Loyalty),
        8
    );
    assert_eq!(game.counter_count(animated_walker, CounterKind::Loyalty), 3);
    assert_eq!(game.object_view(animated_walker).damage, 5);
    assert_eq!(game.counter_count(ordinary_walker, CounterKind::Loyalty), 3);
}

#[test]
fn bontu_sweeps_creatures_and_freezes_later_lands_for_one_untap() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Bontu's Last Reckoning", Zone::Hand);
    let creature = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let survivor = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    game.state.objects[survivor as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
    let enemy_land = put(&mut game, Q, "Forest", Zone::Battlefield);
    let land = put(&mut game, P, "Swamp", Zone::Battlefield);
    game.state.objects[enemy_land as usize].tapped = true;
    act(&mut game, Action::TapMana { card: land });
    cast(&mut game, spell, None);
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
    assert!(game.on_battlefield(survivor));
    let late = put(&mut game, P, "Swamp", Zone::Hand);
    act(&mut game, Action::PlayLand { card: late });
    act(&mut game, Action::TapMana { card: late });
    next_turn(&mut game);
    assert!(!game.object_view(enemy_land).tapped);
    next_turn(&mut game);
    assert!(game.object_view(land).tapped && game.object_view(late).tapped);
    next_turn(&mut game);
    next_turn(&mut game);
    assert!(!game.object_view(land).tapped && !game.object_view(late).tapped);
}

#[test]
fn doomfall_assigns_each_mode_to_the_correct_chooser() {
    for mode in 0..2 {
        let mut game = scenario(P);
        let spell = put(&mut game, P, "Doomfall", Zone::Hand);
        let creature = put(&mut game, Q, "Gladecover Scout", Zone::Battlefield);
        let other = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
        let nonland = put(&mut game, Q, "Shock", Zone::Hand);
        let land = put(&mut game, Q, "Island", Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: spell });
        act(&mut game, Action::ChooseMode { mode });
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(P),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(Q),
            },
        );
        pay(&mut game);
        pass_pair(&mut game);
        if mode == 0 {
            assert_eq!(game.actor(), Some(Q));
            let object = game.object_ref(creature);
            act(&mut game, Action::SelectResolutionExile { object });
            assert_eq!(game.object_view(creature).zone, Zone::Exile);
            assert!(game.on_battlefield(other));
            assert_eq!(game.object_view(nonland).zone, Zone::Hand);
        } else {
            assert_eq!(game.actor(), Some(P));
            let land_ref = game.object_ref(land);
            let object = game.object_ref(nonland);
            assert!(game.observe(P).known_hand.contains(&land_ref));
            reject(
                &mut game,
                Action::ChooseHandCard {
                    object: Some(land_ref),
                },
            );
            act(
                &mut game,
                Action::ChooseHandCard {
                    object: Some(object),
                },
            );
            assert_eq!(game.object_view(nonland).zone, Zone::Exile);
            assert_eq!(game.object_view(land).zone, Zone::Hand);
            assert!(game.on_battlefield(creature));
        }
    }
}

#[test]
fn hazoret_casts_an_eligible_exact_exile_and_forbids_next_land_untap() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Hazoret's Undying Fury", Zone::Hand);
    let land = put(&mut game, P, "Mountain", Zone::Battlefield);
    act(&mut game, Action::TapMana { card: land });
    let previous = game.state.players[P.index()].library.to_vec();
    for card in previous {
        game.move_object(card, Zone::Graveyard);
    }
    let spell_card = put(&mut game, P, "Lightning Strike", Zone::Library);
    let oversized = put(&mut game, P, "Colossal Dreadmaw", Zone::Library);
    let library_land = put(&mut game, P, "Island", Zone::Library);
    cast(&mut game, spell, None);
    pass_pair(&mut game);
    for card in [spell_card, oversized, library_land] {
        assert_eq!(game.object_view(card).zone, Zone::Exile);
    }
    let free = |card| Action::CastExiledDuringResolution {
        object: game.object_ref(card),
        face: CastFace::Normal,
    };
    let eligible = free(spell_card);
    let expensive = free(oversized);
    let illegal_land = free(library_land);
    reject(&mut game, expensive);
    reject(&mut game, illegal_land);
    let mut decline = game.clone();
    act(&mut decline, Action::FinishResolutionCasts);
    next_turn(&mut decline);
    next_turn(&mut decline);
    assert!(decline.object_view(land).tapped);
    assert_eq!(decline.object_view(spell_card).zone, Zone::Exile);
    act(&mut game, eligible);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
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
    assert_eq!(game.state.players[Q.index()].life, 17);
    assert_eq!(game.object_view(oversized).zone, Zone::Exile);
}

#[test]
fn lilianas_defeat_targets_black_and_charges_a_liliana_controller() {
    for (name, indestructible, life, zone) in [
        ("Liliana, Dreadhorde General", false, 17, Zone::Graveyard),
        ("Liliana, Dreadhorde General", true, 17, Zone::Battlefield),
        ("Sorin, Imperious Bloodlord", false, 20, Zone::Graveyard),
    ] {
        let mut game = scenario(P);
        let caster_card = put(&mut game, P, "Liliana's Defeat", Zone::Hand);
        let victim = put(&mut game, P, name, Zone::Battlefield);
        game.add_counter(victim, CounterKind::Loyalty, 5);
        let reference = game.object_ref(victim);
        game.change_controller(reference, Q);
        if indestructible {
            game.state.objects[victim as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
        }
        let wrong_color = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
        act(&mut game, Action::AnnounceCast { card: caster_card });
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(wrong_color),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(victim),
            },
        );
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(victim).zone, zone);
        assert_eq!(game.state.players[P.index()].life, 20);
        assert_eq!(game.state.players[Q.index()].life, life);
    }
}

#[test]
fn chandras_defeat_rummages_only_for_chandra_even_when_damage_is_prevented() {
    for (name, prevented) in [("Chandra, Awakened Inferno", true), ("Goblin Piker", false)] {
        let mut game = scenario(P);
        let spell = put(&mut game, P, "Chandra's Defeat", Zone::Hand);
        let victim = put(&mut game, Q, name, Zone::Battlefield);
        let discard = put(&mut game, P, "Island", Zone::Hand);
        if prevented {
            game.add_counter(victim, CounterKind::Loyalty, 5);
            let shield = put(&mut game, Q, "The Wanderer", Zone::Battlefield);
            game.add_counter(shield, CounterKind::Loyalty, 5);
        }
        act(&mut game, Action::AnnounceCast { card: spell });
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(Q),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(victim),
            },
        );
        pay(&mut game);
        pass_pair(&mut game);
        if prevented {
            let mut decline = game.clone();
            act(&mut decline, Action::DeclineEffectPayment);
            settle(&mut decline);
            assert_eq!(decline.state.players[P.index()].cards_drawn_this_turn, 0);
            assert_eq!(game.counter_count(victim, CounterKind::Loyalty), 5);
            act(&mut game, Action::Discard { card: discard });
            if game.legal_actions().contains(&Action::DeclineEffectPayment) {
                act(&mut game, Action::DeclineEffectPayment);
            }
            settle(&mut game);
            assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
            assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
        } else {
            settle(&mut game);
            assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
            assert_eq!(game.object_view(discard).zone, Zone::Hand);
            assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 0);
        }
    }
}

#[test]
fn hailfire_resolves_three_independent_payments_and_supports_zero() {
    for value in [0, 3] {
        let mut game = scenario(P);
        let spell = put(&mut game, P, "Torment of Hailfire", Zone::Hand);
        let discard = put(&mut game, Q, "Island", Zone::Hand);
        let permanent = put(&mut game, Q, "Arcane Signet", Zone::Battlefield);
        act(&mut game, Action::AnnounceCast { card: spell });
        act(&mut game, Action::ChooseX { value });
        pay(&mut game);
        if value == 0 {
            settle(&mut game);
            assert_eq!(game.state.players[Q.index()].life, 20);
            assert_eq!(game.object_view(discard).zone, Zone::Hand);
            assert!(game.on_battlefield(permanent));
            continue;
        }
        pass_pair(&mut game);
        assert_eq!(game.actor(), Some(Q));
        assert!(game.observe(P).effect_choice.is_none());
        act(&mut game, Action::Discard { card: discard });
        let object = game.object_ref(permanent);
        act(&mut game, Action::Sacrifice { object });
        if game.legal_actions().contains(&Action::DeclineEffectPayment) {
            act(&mut game, Action::DeclineEffectPayment);
        }
        assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
        assert_eq!(game.object_view(permanent).zone, Zone::Graveyard);
        assert_eq!(game.state.players[Q.index()].life, 17);
    }
}

#[test]
fn scarabs_follows_the_attached_players_upkeep_and_exact_payer() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Torment of Scarabs", Zone::Hand);
    let discard = put(&mut game, Q, "Island", Zone::Hand);
    cast(&mut game, spell, Some(Target::Player(Q)));
    settle(&mut game);
    game.begin_step(Step::Upkeep);
    assert!(game.state.stack.is_empty() && game.state.pending_triggers.is_empty());
    game.state.active = Q;
    game.begin_step(Step::Upkeep);
    game.give_priority();
    game.prepare_triggers();
    assert_eq!(game.state.stack.len(), 1);
    game.move_object(spell, Zone::Graveyard);
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(Q));
    let mut decline = game.clone();
    act(&mut decline, Action::DeclineEffectPayment);
    assert_eq!(decline.state.players[Q.index()].life, 17);
    act(&mut game, Action::Discard { card: discard });
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
    assert_eq!(game.state.players[P.index()].life, 20);
    assert_eq!(game.state.players[Q.index()].life, 20);
}
