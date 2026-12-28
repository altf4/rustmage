use super::*;

fn choose_target(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
}

fn choose_optional(game: &mut Game, accept: bool) {
    act(game, Action::ChooseOptional { accept });
}

fn optional_library_bottom(game: &mut Game) {
    for _ in 0..4 {
        if !game
            .legal_actions()
            .iter()
            .any(|a| matches!(a, Action::OrderLibraryBottom { .. }))
        {
            return;
        }
        choose(game, |a| matches!(a, Action::OrderLibraryBottom { .. }));
    }
}

fn finish_scry(game: &mut Game, expected: usize) {
    let pending = game.observe(P).library_choice.unwrap();
    assert!(!pending.surveil);
    assert_eq!(pending.remaining.len(), expected);
    assert!(game.observe(O).library_choice.is_none());
    for row in pending.remaining {
        act(
            game,
            Action::ArrangeLibrary {
                card: row.id,
                destination: LibraryDestination::Top,
            },
        );
    }
}

#[test]
fn quartermaster_offers_both_equipment_and_vehicle_and_keeps_its_search_private() {
    let mut game = scenario(P);
    let source = hand(&mut game, "Deadeye Quartermaster");
    let vehicle = put(&mut game, P, "Weatherlight", Zone::Library);
    let equipment = put(&mut game, P, "Short Sword", Zone::Library);
    let invalid = put(&mut game, P, "Grizzly Bears", Zone::Library);
    cast(&mut game, source, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    let unchanged_library = game.state.players[P.index()].library.clone();
    let mut decline = game.clone();
    choose_optional(&mut decline, false);
    assert_eq!(decline.state.players[P.index()].library, unchanged_library);
    assert_eq!(decline.object_view(vehicle).zone, Zone::Library);
    choose_optional(&mut game, true);
    assert!(
        game.legal_actions()
            .contains(&Action::ChooseSearch { card: vehicle })
    );
    reject(&mut game, Action::ChooseSearch { card: invalid });
    assert!(
        !game
            .observe(O)
            .objects
            .iter()
            .any(|row| row.id == equipment)
    );
    act(&mut game, Action::ChooseSearch { card: equipment });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    settle(&mut game);
    assert_eq!(game.object_view(equipment).zone, Zone::Hand);
}

#[test]
fn waters_creates_a_hexproof_merfolk_on_cast_and_sneak_observes_its_entry() {
    let mut game = scenario(P);
    battlefield(&mut game, "Deeproot Waters");
    let sneak = battlefield(&mut game, "River Sneak");
    let merfolk = Card::from_catalogue_id(5576);
    let without = hand(&mut game, "Grizzly Bears");
    cast(&mut game, without, None);
    settle(&mut game);
    assert_eq!(count_card(&game, P, merfolk), 0);

    let changeling = hand(&mut game, "Universal Automaton");
    cast(&mut game, changeling, None);
    pass_pair(&mut game);
    assert_eq!(game.object_view(changeling).zone, Zone::Stack);
    assert_eq!(count_card(&game, P, merfolk), 1);
    settle(&mut game);
    assert_eq!(stats(&game, sneak), (3, 3));
    assert!(
        game.observe(P)
            .objects
            .iter()
            .any(|row| row.zone == Zone::Battlefield
                && row.card == merfolk
                && row.keywords.contains(Keywords::HEXPROOF))
    );
    assert!(
        game.object_view(sneak)
            .keywords
            .contains(Keywords::CANT_BE_BLOCKED)
    );
}

#[test]
fn emissary_explores_an_exact_nonland_with_a_counter_and_a_real_graveyard_choice() {
    let mut game = scenario(P);
    let emissary = hand(&mut game, "Emissary of Sunrise");
    let top = put(&mut game, P, "Shock", Zone::Library);
    cast(&mut game, emissary, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    let object = game.object_ref(top);
    act(
        &mut game,
        Action::ChooseExplore {
            object,
            graveyard: true,
        },
    );
    assert_eq!(game.object_view(top).zone, Zone::Graveyard);
    assert_eq!(stats(&game, emissary), (3, 2));
    assert!(
        game.object_view(emissary)
            .keywords
            .contains(Keywords::FIRST_STRIKE)
    );
}

#[test]
fn melody_changes_control_of_the_exact_creature_matching_paid_x() {
    let mut game = scenario(P);
    let melody = hand(&mut game, "Entrancing Melody");
    let bear = put(&mut game, O, "Grizzly Bears", Zone::Battlefield);
    let dino = put(&mut game, O, "Colossal Dreadmaw", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: melody });
    act(&mut game, Action::ChooseX { value: 2 });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(dino),
        },
    );
    choose_target(&mut game, Target::Card(bear));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(bear).controller, P);
    assert_eq!(game.object_view(bear).owner, O);
    assert_eq!(game.object_view(dino).controller, O);
    assert_eq!(game.object_view(melody).zone, Zone::Graveyard);
}

#[test]
fn binding_exiles_a_nonland_and_prohibits_its_name_until_the_exact_binding_leaves() {
    let mut game = scenario(P);
    let binding = hand(&mut game, "Ixalan's Binding");
    let bear = put(&mut game, O, "Grizzly Bears", Zone::Battlefield);
    let copy = put(&mut game, O, "Grizzly Bears", Zone::Hand);
    let land = put(&mut game, O, "Forest", Zone::Battlefield);
    cast(&mut game, binding, None);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    choose_target(&mut game, Target::Card(bear));
    settle(&mut game);
    assert_eq!(game.object_view(bear).zone, Zone::Exile);

    game.state.active = O;
    game.state.priority = O;
    reject(&mut game, Action::AnnounceCast { card: copy });
    let mut transferred = game.clone();
    let friendly_copy = hand(&mut transferred, "Grizzly Bears");
    let clutches = put(&mut transferred, O, "In Bolas's Clutches", Zone::Hand);
    cast(&mut transferred, clutches, Some(Target::Card(binding)));
    settle(&mut transferred);
    assert_eq!(transferred.object_view(binding).controller, O);
    cast(&mut transferred, copy, None);
    settle(&mut transferred);
    assert_eq!(transferred.object_view(copy).zone, Zone::Battlefield);
    transferred.state.active = P;
    transferred.state.priority = P;
    reject(
        &mut transferred,
        Action::AnnounceCast {
            card: friendly_copy,
        },
    );

    game.move_object(binding, Zone::Graveyard);
    assert_eq!(game.object_view(bear).zone, Zone::Battlefield);
    cast(&mut game, copy, None);
    settle(&mut game);
    assert_eq!(game.object_view(copy).zone, Zone::Battlefield);
}

#[test]
fn copied_bindings_prohibit_only_the_names_each_exact_copy_exiled() {
    let mut game = scenario(P);
    let binding = hand(&mut game, "Ixalan's Binding");
    let bear = put(&mut game, O, "Grizzly Bears", Zone::Battlefield);
    let raptor = put(&mut game, O, "Raptor Companion", Zone::Battlefield);
    let same_bear = put(&mut game, O, "Grizzly Bears", Zone::Hand);
    let same_raptor = put(&mut game, O, "Raptor Companion", Zone::Hand);
    let unrelated = put(&mut game, O, "Headwater Sentries", Zone::Hand);
    let duplicate = hand(&mut game, "Doppelgang");
    cast(&mut game, binding, None);
    pass_pair(&mut game);
    choose_target(&mut game, Target::Card(bear));
    settle(&mut game);
    act(&mut game, Action::AnnounceCast { card: duplicate });
    act(&mut game, Action::ChooseX { value: 1 });
    choose_target(&mut game, Target::Card(binding));
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay(&mut game);
    pass_pair(&mut game);
    choose_target(&mut game, Target::Card(raptor));
    settle(&mut game);
    assert_eq!(game.object_view(bear).zone, Zone::Exile);
    assert_eq!(game.object_view(raptor).zone, Zone::Exile);

    game.state.active = O;
    game.state.priority = O;
    let cast_bear = Action::AnnounceCast { card: same_bear };
    let cast_raptor = Action::AnnounceCast { card: same_raptor };
    let can_cast = |game: &Game, card: CardId| {
        game.legal_actions().iter().any(|action| {
            matches!(action,
            Action::AnnounceCast { card: id } | Action::Cast { card: id, .. } if *id == card)
        })
    };
    reject(&mut game, cast_bear);
    reject(&mut game, cast_raptor.clone());
    assert!(can_cast(&game, unrelated));

    game.move_object(binding, Zone::Graveyard);
    assert_eq!(game.object_view(bear).zone, Zone::Battlefield);
    assert!(can_cast(&game, same_bear));
    reject(&mut game, cast_raptor);
    let departed = game.object_ref(raptor);
    game.move_object(raptor, Zone::Graveyard);
    game.move_object(raptor, Zone::Exile);
    assert_ne!(game.object_ref(raptor), departed);
    assert!(can_cast(&game, same_raptor));
}

#[test]
fn dispersal_costs_one_generic_less_with_a_pirate_and_demands_four_from_the_spell_controller() {
    let mut game = scenario(O);
    let pirate = battlefield(&mut game, "Sailor of Means");
    let dispersal = hand(&mut game, "Lookout's Dispersal");
    let incoming = put(&mut game, O, "Shock", Zone::Hand);
    game.state.players[O.index()].mana = [0, 0, 0, 1, 0, 0];
    cast(&mut game, incoming, Some(Target::Player(P)));
    act(&mut game, Action::Pass);
    game.state.players[P.index()].mana = [0, 1, 0, 0, 0, 1];
    let mut no_pirate = game.clone();
    no_pirate.move_object(pirate, Zone::Graveyard);
    reject(&mut no_pirate, Action::AnnounceCast { card: dispersal });
    cast(&mut game, dispersal, Some(Target::Spell(incoming)));
    assert_eq!(game.state.players[P.index()].mana, [0; 6]);
    let mut can_pay = game.clone();
    can_pay.state.players[O.index()].mana = [0, 0, 0, 0, 0, 4];
    pass_pair(&mut can_pay);
    choose(&mut can_pay, |a| {
        matches!(a, Action::PayResolutionMana { .. })
    });
    settle(&mut can_pay);
    assert_eq!(can_pay.state.players[P.index()].life, 18);
    pass_pair(&mut game);
    if game
        .legal_actions()
        .contains(&Action::DeclineResolutionMana)
    {
        act(&mut game, Action::DeclineResolutionMana);
    }
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 20);
}

#[test]
fn voyage_uses_prebounce_mana_value_and_sheltering_light_keeps_the_target_indestructible() {
    for (name, should_scry) in [("Grizzly Bears", true), ("Colossal Dreadmaw", false)] {
        let mut game = scenario(P);
        let voyage = hand(&mut game, "Perilous Voyage");
        let enemy = put(&mut game, O, name, Zone::Battlefield);
        cast(&mut game, voyage, Some(Target::Card(enemy)));
        pass_pair(&mut game);
        assert_eq!(game.object_view(enemy).zone, Zone::Hand);
        if should_scry {
            finish_scry(&mut game, 2);
        } else {
            assert!(game.observe(P).library_choice.is_none());
        }
        settle(&mut game);
    }
    let mut game = scenario(P);
    let light = hand(&mut game, "Sheltering Light");
    let bear = battlefield(&mut game, "Grizzly Bears");
    cast(&mut game, light, Some(Target::Card(bear)));
    pass_pair(&mut game);
    assert!(
        game.object_view(bear)
            .keywords
            .contains(Keywords::INDESTRUCTIBLE)
    );
    finish_scry(&mut game, 1);
    let shock = hand(&mut game, "Shock");
    cast(&mut game, shock, Some(Target::Card(bear)));
    settle(&mut game);
    assert_eq!(game.object_view(bear).zone, Zone::Battlefield);
    assert_eq!(game.object_view(bear).damage, 2);
}

#[test]
fn priest_reveals_an_exact_dinosaur_and_sacrifices_to_retrieve_a_different_one() {
    let mut game = scenario(P);
    let priest = battlefield(&mut game, "Priest of the Wakening Sun");
    let dinosaur = hand(&mut game, "Colossal Dreadmaw");
    let invalid = hand(&mut game, "Grizzly Bears");
    let rex = put(&mut game, P, "Charging Monstrosaur", Zone::Library);
    start_step(&mut game, Step::Upkeep);
    pass_pair(&mut game);
    let pick = |object| Action::ChooseHandCard {
        object: Some(object),
    };
    let invalid = game.object_ref(invalid);
    let dinosaur = game.object_ref(dinosaur);
    reject(&mut game, pick(invalid));
    assert!(
        !game
            .observe(O)
            .objects
            .iter()
            .any(|row| row.reference == dinosaur)
    );
    act(&mut game, pick(dinosaur));
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 22);
    assert_eq!(game.object_view(dinosaur.card).zone, Zone::Hand);
    game.state.players[P.index()].mana = [2, 0, 0, 0, 0, 3];
    act(&mut game, activation(priest, 0));
    pay(&mut game);
    assert_eq!(game.object_view(priest).zone, Zone::Graveyard);
    pass_pair(&mut game);
    let mut fail_to_find = game.clone();
    act(&mut fail_to_find, Action::FinishSearch);
    settle(&mut fail_to_find);
    assert_eq!(fail_to_find.object_view(rex).zone, Zone::Library);
    assert_eq!(fail_to_find.object_view(priest).zone, Zone::Graveyard);

    act(&mut game, Action::ChooseSearch { card: rex });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    assert_eq!(game.object_view(rex).zone, Zone::Hand);
}

#[test]
fn azcanta_transforms_after_its_own_surveil_then_reveals_only_a_noncreature_nonland() {
    let mut game = scenario(P);
    let search = hand(&mut game, "Search for Azcanta");
    cast(&mut game, search, None);
    settle(&mut game);
    for _ in 0..6 {
        put(&mut game, P, "Forest", Zone::Graveyard);
    }
    let land = put(&mut game, P, "Island", Zone::Library);
    let creature = put(&mut game, P, "Grizzly Bears", Zone::Library);
    let match_card = put(&mut game, P, "Shock", Zone::Library);
    let top = put(&mut game, P, "Forest", Zone::Library);
    let before = game.object_ref(search);
    start_step(&mut game, Step::Upkeep);
    pass_pair(&mut game);
    assert!(game.observe(P).library_choice.unwrap().surveil);
    assert!(game.observe(O).library_choice.is_none());
    let mut keep_top = game.clone();
    act(
        &mut keep_top,
        Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Top,
        },
    );
    assert_eq!(keep_top.object_view(search).kinds & 2, 0);
    act(
        &mut game,
        Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Graveyard,
        },
    );
    choose_optional(&mut game, true);
    assert_eq!(game.object_ref(search), before);
    assert_eq!(game.object_view(search).name, "Azcanta, the Sunken Ruin");
    let mut mana = game.clone();
    let blue_before = mana.state.players[P.index()].mana[1];
    choose(&mut mana, |action| {
        matches!(action, Action::ActivateMana { card, production, .. }
        if *card == search && *production == [0, 1, 0, 0, 0, 0])
    });
    assert_eq!(mana.state.players[P.index()].mana[1], blue_before + 1);
    assert!(mana.object_view(search).tapped);
    game.state.players[P.index()].mana = [0, 1, 0, 0, 0, 2];
    act(&mut game, activation(search, 1));
    pay(&mut game);
    pass_pair(&mut game);
    for card in [land, creature] {
        reject(&mut game, Action::SelectLibrary { card });
    }
    act(&mut game, Action::SelectLibrary { card: match_card });
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(&mut game, Action::FinishLibrarySelection);
    }
    optional_library_bottom(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(match_card).zone, Zone::Hand);
    assert_eq!(game.object_view(land).zone, Zone::Library);
    assert!(game.object_view(search).tapped);
}

#[test]
fn caller_taps_the_opponents_whole_creature_cohort_and_avatar_wipes_only_from_hand() {
    let mut game = scenario(P);
    let friend = battlefield(&mut game, "Grizzly Bears");
    let enemy = put(&mut game, O, "Grizzly Bears", Zone::Battlefield);
    let enemy_dino = put(&mut game, O, "Colossal Dreadmaw", Zone::Battlefield);
    let enemy_land = put(&mut game, O, "Forest", Zone::Battlefield);
    let caller = hand(&mut game, "Tempest Caller");
    cast(&mut game, caller, None);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    choose_target(&mut game, Target::Player(O));
    settle(&mut game);
    assert!(game.object_view(enemy).tapped);
    assert!(game.object_view(enemy_dino).tapped);
    assert!(!game.object_view(enemy_land).tapped);
    assert!(!game.object_view(friend).tapped);

    let avatar = hand(&mut game, "Wakening Sun's Avatar");
    let mut reanimated = game.clone();
    reanimated.move_object(avatar, Zone::Graveyard);
    reanimated.move_object(avatar, Zone::Battlefield);
    reanimated.prepare_triggers();
    settle(&mut reanimated);
    assert_eq!(reanimated.object_view(friend).zone, Zone::Battlefield);
    assert_eq!(reanimated.object_view(enemy).zone, Zone::Battlefield);

    game.state.players[P.index()].mana = [8; 6];
    cast(&mut game, avatar, None);
    settle(&mut game);
    for id in [friend, enemy, caller] {
        assert_eq!(game.object_view(id).zone, Zone::Graveyard);
    }
    for id in [avatar, enemy_dino, enemy_land] {
        assert_eq!(game.object_view(id).zone, Zone::Battlefield);
    }
}

#[test]
fn grasping_current_finds_ingenious_jace_and_his_abilities_use_their_exact_targets() {
    let mut game = scenario(P);
    let current = hand(&mut game, "Grasping Current");
    let jace = put(&mut game, P, "Jace, Ingenious Mind-Mage", Zone::Graveyard);
    let friend = battlefield(&mut game, "Grizzly Bears");
    let enemy = put(&mut game, O, "Grizzly Bears", Zone::Battlefield);
    announce(
        &mut game,
        current,
        &[Target::Card(friend), Target::Card(enemy)],
    );
    for _ in 0..12 {
        if game.state.resolving.is_none() && game.state.stack.is_empty() {
            break;
        }
        choose(&mut game, |a| {
            matches!(
                a,
                Action::Pass
                    | Action::ChooseOptional { accept: true }
                    | Action::ChooseSearchZones {
                        library: false,
                        graveyard: true
                    }
                    | Action::FinishSearch
            ) || matches!(a, Action::ChooseSearch { card } if *card == jace)
        });
    }
    assert_eq!(game.object_view(friend).zone, Zone::Hand);
    assert_eq!(game.object_view(enemy).zone, Zone::Hand);
    assert_eq!(game.object_view(jace).zone, Zone::Hand);
    game.state.players[P.index()].mana = [8; 6];
    cast(&mut game, jace, None);
    settle(&mut game);
    assert_eq!(game.object_view(jace).counters.loyalty, 5);
    let sentinel = battlefield(&mut game, "Jace's Sentinel");
    assert_eq!(stats(&game, sentinel), (2, 3));
    assert!(
        game.object_view(sentinel)
            .keywords
            .contains(Keywords::CANT_BE_BLOCKED)
    );

    let mut draws = game.clone();
    act(&mut draws, activation(jace, 0));
    pay(&mut draws);
    settle(&mut draws);
    assert_eq!(draws.state.players[P.index()].cards_drawn_this_turn, 1);
    assert_eq!(draws.object_view(jace).counters.loyalty, 6);
    let mut untaps = game.clone();
    untaps.state.objects[sentinel as usize].tapped = true;
    act(&mut untaps, activation(jace, 1));
    pay(&mut untaps);
    settle(&mut untaps);
    assert!(!untaps.object_view(sentinel).tapped);

    game.add_counter(jace, CounterKind::Loyalty, 4);
    let new_enemy = put(&mut game, O, "Colossal Dreadmaw", Zone::Battlefield);
    act(&mut game, activation(jace, 2));
    choose_target(&mut game, Target::Card(new_enemy));
    act(&mut game, Action::FinishTargets);
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    assert_eq!(game.object_view(new_enemy).controller, P);
    assert_eq!(game.object_view(jace).zone, Zone::Graveyard);
    assert_eq!(stats(&game, sentinel), (1, 3));
}

#[test]
fn cunning_jace_loots_once_for_two_attackers_and_creates_its_exact_copies_and_illusions() {
    let mut game = scenario(P);
    let jace = hand(&mut game, "Jace, Cunning Castaway");
    let discard = hand(&mut game, "Forest");
    cast(&mut game, jace, None);
    settle(&mut game);
    assert_eq!(game.object_view(jace).counters.loyalty, 3);
    let mut illusion = game.clone();
    act(&mut illusion, activation(jace, 1));
    pay(&mut illusion);
    settle(&mut illusion);
    let token = Card::from_catalogue_id(17202);
    assert_eq!(count_card(&illusion, P, token), 1);
    assert_eq!(illusion.object_view(jace).counters.loyalty, 1);
    let creature = illusion
        .observe(P)
        .objects
        .into_iter()
        .find(|row| row.zone == Zone::Battlefield && row.card == token)
        .unwrap()
        .id;
    let manipulator = battlefield(&mut illusion, "Icy Manipulator");
    act(&mut illusion, activation(manipulator, 0));
    choose_target(&mut illusion, Target::Card(creature));
    pay(&mut illusion);
    settle(&mut illusion);
    assert!(illusion.object_view(creature).tapped);
    assert_eq!(count_card(&illusion, P, token), 1);
    let shock = hand(&mut illusion, "Shock");
    cast(&mut illusion, shock, Some(Target::Card(creature)));
    pass_pair(&mut illusion);
    assert_eq!(count_card(&illusion, P, token), 0);
    assert_eq!(illusion.object_view(shock).zone, Zone::Stack);
    settle(&mut illusion);

    let mut copies = game.clone();
    copies.add_counter(jace, CounterKind::Loyalty, 2);
    act(&mut copies, activation(jace, 2));
    pay(&mut copies);
    settle(&mut copies);
    assert_eq!(copies.object_view(jace).zone, Zone::Graveyard);
    let recipe = Card::from_name("Jace, Cunning Castaway").unwrap();
    assert_eq!(count_card(&copies, P, recipe), 2);
    assert!(
        copies
            .observe(P)
            .objects
            .iter()
            .filter(|row| row.card == recipe && row.zone == Zone::Battlefield)
            .all(|row| !row.is_legendary() && row.counters.loyalty == 3)
    );

    act(&mut game, activation(jace, 0));
    pay(&mut game);
    settle(&mut game);
    let attackers = [
        battlefield(&mut game, "Grizzly Bears"),
        battlefield(&mut game, "Grizzly Bears"),
    ];
    declare(&mut game, &attackers);
    for _ in 0..12 {
        if game
            .legal_actions()
            .contains(&Action::Discard { card: discard })
        {
            break;
        }
        choose(&mut game, |a| {
            matches!(
                a,
                Action::Pass | Action::FinishBlockers | Action::PutTrigger { .. }
            )
        });
    }
    act(&mut game, Action::Discard { card: discard });
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
    assert_eq!(game.state.players[O.index()].life, 16);
}
