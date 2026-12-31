//! Green and multicolor Eldrazi and their colorless support.
use crate::support::*;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

#[test]
fn sire_exiles_from_the_land_entrant_after_that_land_changes_control() {
    const STEAL_LAND: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::LAND)),
            &[Instruction::GainControl {
                subject: Subject::Targets,
                controller: PlayerSet::Controller,
            }],
        ),
        ..CardRules::EMPTY
    };
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(opt, &STEAL_LAND)]);
    let opponent = Player::P0;
    let controller = opponent.other();
    let mut game = scenario(opponent);
    let sire = put(
        &mut game,
        controller,
        "Sire of Stagnation",
        Zone::Battlefield,
    );
    assert_eq!(game.object_view(sire).colors, 0);
    let land = put(&mut game, opponent, "Island", Zone::Hand);
    let steal = spawn(&mut game, controller, opt, Zone::Hand);
    let exiled = ["Mountain", "Swamp"].map(|name| put(&mut game, opponent, name, Zone::Library));
    let drawn = ["Plains", "Forest"].map(|name| put(&mut game, controller, name, Zone::Library));

    act(&mut game, Action::PlayLand { card: land });
    assert_eq!(game.object_view(land).controller, opponent);
    assert_eq!(game.state.stack.len(), 1);
    assert_eq!(game.state.stack[0].controller, controller);
    assert_eq!(game.actor(), Some(opponent));
    act(&mut game, Action::Pass);
    cast(&mut game, steal, Some(Target::Card(land)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);

    assert_eq!(game.object_view(land).controller, controller);
    assert_eq!(game.state.stack.len(), 1);
    for id in exiled.into_iter().chain(drawn) {
        assert_eq!(game.object_view(id).zone, Zone::Library);
    }
    settle(&mut game);
    for id in exiled {
        assert_eq!(game.object_view(id).zone, Zone::Exile);
        assert!(
            game.observe(controller)
                .objects
                .iter()
                .any(|object| object.id == id)
        );
    }
    for id in drawn {
        assert_eq!(game.object_view(id).zone, Zone::Hand);
    }
}

#[test]
fn return_the_favor_copies_sires_draw_but_both_triggers_exile_from_the_land_entrant() {
    let entrant = Player::P0;
    let owner = entrant.other();
    let mut game = scenario(entrant);
    let sire = put(&mut game, owner, "Sire of Stagnation", Zone::Battlefield);
    let source = game.object_ref(sire);
    let land = put(&mut game, entrant, "Island", Zone::Hand);
    let favor = put(&mut game, entrant, "Return the Favor", Zone::Hand);
    let [
        entrant_next,
        original_exile_a,
        original_exile_b,
        copy_draw_a,
        copy_draw_b,
        copy_exile_a,
        copy_exile_b,
    ] = [
        "Opt", "Forest", "Island", "Plains", "Swamp", "Mountain", "Shock",
    ]
    .map(|name| put(&mut game, entrant, name, Zone::Library));
    let original_exiles = [original_exile_a, original_exile_b];
    let copy_draws = [copy_draw_a, copy_draw_b];
    let copy_exiles = [copy_exile_a, copy_exile_b];
    let [owner_next, owner_draw_a, owner_draw_b] = ["Grizzly Bears", "Island", "Forest"]
        .map(|name| put(&mut game, owner, name, Zone::Library));
    let owner_draws = [owner_draw_a, owner_draw_b];
    let library_counts = |game: &Game| {
        [entrant, owner].map(|player| game.state.players[player.index()].library.len())
    };
    let [entrant_library, owner_library] = library_counts(&game);

    act(&mut game, Action::PlayLand { card: land });
    assert_eq!(game.state.stack.len(), 1);
    let trigger = &game.state.stack[0];
    assert_eq!(trigger.controller, owner);
    assert_eq!(trigger.source.unwrap().object, source);
    let original = trigger.id;

    act(&mut game, Action::AnnounceCast { card: favor });
    act(&mut game, Action::ChooseMode { mode: 0 });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Stack(original),
        },
    );
    pay(&mut game);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.object_view(favor).zone, Zone::Graveyard);
    assert_eq!(game.state.stack.len(), 2);
    assert_eq!(game.state.stack[0].id, original);
    let copy = &game.state.stack[1];
    assert!(copy.is_copy);
    assert_eq!(copy.controller, entrant);
    assert_eq!(copy.source.unwrap().object, source);
    assert_eq!(library_counts(&game), [entrant_library, owner_library]);
    for id in copy_exiles
        .into_iter()
        .chain(copy_draws)
        .chain(original_exiles)
        .chain(owner_draws)
    {
        assert_eq!(game.object_view(id).zone, Zone::Library);
    }

    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.state.stack.len(), 1);
    assert_eq!(game.state.stack[0].id, original);
    for id in copy_exiles {
        assert_eq!(game.object_view(id).zone, Zone::Exile);
    }
    for id in copy_draws {
        assert_eq!(game.object_view(id).zone, Zone::Hand);
    }
    for id in original_exiles.into_iter().chain(owner_draws) {
        assert_eq!(game.object_view(id).zone, Zone::Library);
    }
    assert_eq!(library_counts(&game), [entrant_library - 4, owner_library]);

    settle(&mut game);
    for id in original_exiles.into_iter().chain(copy_exiles) {
        assert_eq!(game.object_view(id).zone, Zone::Exile);
        assert_eq!(game.object_view(id).owner, entrant);
    }
    for id in owner_draws {
        assert_eq!(game.object_view(id).zone, Zone::Hand);
    }
    assert_eq!(
        library_counts(&game),
        [entrant_library - 6, owner_library - 2]
    );
    assert_eq!(game.top_library_card(entrant), Some(entrant_next));
    assert_eq!(game.top_library_card(owner), Some(owner_next));
    assert_eq!(game.object_view(sire).controller, owner);
}

#[test]
fn sire_triggers_once_per_land_in_an_opposing_batch_and_ignores_own_lands() {
    let opponent = Player::P1;
    let player = opponent.other();
    let mut game = scenario(opponent);
    put(&mut game, player, "Sire of Stagnation", Zone::Battlefield);
    let route = put(&mut game, opponent, "Migration Path", Zone::Hand);
    let basics = ["Mountain", "Swamp"].map(|name| put(&mut game, opponent, name, Zone::Library));
    let draw = ["Plains", "Forest", "Island", "Mountain"]
        .map(|name| put(&mut game, player, name, Zone::Library));
    cast(&mut game, route, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    for card in basics {
        act(&mut game, Action::ChooseSearch { card });
    }
    act(&mut game, Action::FinishSearch);
    choose(&mut game, |action| {
        matches!(action, Action::PutTrigger { .. })
    });
    assert_eq!(game.state.stack.len(), 2);
    let exiled: Vec<_> = game.state.players[opponent.index()]
        .library
        .iter()
        .rev()
        .take(4)
        .copied()
        .collect();
    settle(&mut game);
    for id in exiled {
        assert_eq!(game.object_view(id).zone, Zone::Exile);
    }
    for id in draw {
        assert_eq!(game.object_view(id).zone, Zone::Hand);
    }
    for id in basics {
        assert!(game.object_view(id).tapped);
    }

    let mut own = scenario(player);
    put(&mut own, player, "Sire of Stagnation", Zone::Battlefield);
    let land = put(&mut own, player, "Island", Zone::Hand);
    act(&mut own, Action::PlayLand { card: land });
    assert!(own.state.stack.is_empty());
    assert_eq!(own.state.players[player.index()].cards_drawn_this_turn, 0);
}

#[test]
fn void_attendant_processes_at_activation_and_creates_the_scion_at_resolution() {
    let player = Player::P0;
    let enemy = player.other();
    let mut game = scenario(player);
    let attendant = put(&mut game, player, "Void Attendant", Zone::Battlefield);
    let own = put(&mut game, player, "Plains", Zone::Exile);
    let foreign = put(&mut game, enemy, "Swamp", Zone::Exile);
    let activate = Action::AnnounceActivate {
        card: attendant,
        ability: 0,
        counter_payment: Counters::default(),
    };
    let payment = [0, 0, 0, 0, 1, 1];
    assert_eq!(game.object_view(attendant).colors, 0);
    let mut short = game.clone();
    short.state.players[player.index()].mana = [0; 6];
    reject(&mut short, activate.clone());

    game.state.players[player.index()].mana = payment;
    act(&mut game, activate);
    act(&mut game, Action::PayCosts { payment });
    choose(&mut game, |action| {
        matches!(action, Action::ChooseCastCost { .. })
    });
    let own = game.object_ref(own);
    let foreign = game.object_ref(foreign);
    reject(&mut game, Action::DeclineProcessing);
    reject(&mut game, Action::ProcessExiledCard { object: own });
    assert_eq!(game.object_view(foreign.card).zone, Zone::Exile);
    act(&mut game, Action::ProcessExiledCard { object: foreign });
    assert_eq!(game.object_view(foreign.card).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    assert_eq!(game.controlled_token_ids(player).count(), 0);
    settle(&mut game);
    let tokens: Vec<_> = game.controlled_token_ids(player).collect();
    assert_eq!(tokens.len(), 1);
    let token = game.object_view(tokens[0]);
    assert_eq!(token.card, Card::from_catalogue_id(15990));
    assert_eq!(token.colors, 0);
    assert!(token.has_subtype("Eldrazi") && token.has_subtype("Scion"));
    assert_eq!(stats(&game, token.id), (1, 1));
    assert_eq!(game.object_view(own.card).zone, Zone::Exile);
}

#[test]
fn nullifier_processes_two_only_on_resolution_and_a_legal_uncounterable_target_can_be_chosen() {
    let active = Player::P0;
    let player = active.other();
    for (name, uncounterable) in [("Divination", false), ("Shifting Ceratops", true)] {
        let mut game = scenario(active);
        let spell = put(&mut game, active, name, Zone::Hand);
        let counter = put(&mut game, active, "Negate", Zone::Hand);
        let nullifier = put(&mut game, player, "Ulamog's Nullifier", Zone::Hand);
        let exiled = ["Forest", "Island"].map(|name| put(&mut game, active, name, Zone::Exile));

        cast(&mut game, spell, None);
        act(&mut game, Action::Pass);
        cast(&mut game, nullifier, None);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert!(
            game.keywords(nullifier)
                .contains(Keywords::FLASH.union(Keywords::FLYING))
        );
        assert!(game.observe(player).processor_choice.is_none());
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Spell(spell),
            },
        );

        if !uncounterable {
            let mut stale = game.clone();
            assert_eq!(stale.actor(), Some(active));
            cast(&mut stale, counter, Some(Target::Spell(spell)));
            settle(&mut stale);
            for card in exiled {
                assert_eq!(stale.object_view(card).zone, Zone::Exile);
            }
        }
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        let mut decline = game.clone();
        act(&mut decline, Action::DeclineProcessing);
        settle(&mut decline);
        for card in exiled {
            assert_eq!(decline.object_view(card).zone, Zone::Exile);
        }
        let [first, second] = exiled.map(|id| game.object_ref(id));
        act(&mut game, Action::ProcessExiledCard { object: first });
        assert_eq!(game.object_view(first.card).zone, Zone::Exile);
        reject(&mut game, Action::ProcessExiledCard { object: first });
        act(&mut game, Action::ProcessExiledCard { object: second });
        for card in exiled {
            assert_eq!(game.object_view(card).zone, Zone::Graveyard);
        }
        assert_eq!(
            game.object_view(spell).zone,
            if uncounterable {
                Zone::Stack
            } else {
                Zone::Graveyard
            }
        );
        settle(&mut game);
    }
}

#[test]
fn unnatural_aggression_applies_its_exile_replacement_only_to_the_opposing_target() {
    let player = Player::P0;
    let enemy = player.other();
    let mut game = scenario(player);
    let ally = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let foe = put(&mut game, enemy, "Grizzly Bears", Zone::Battlefield);
    let fight = put(&mut game, player, "Unnatural Aggression", Zone::Hand);
    let bounce = put(&mut game, enemy, "Boomerang", Zone::Hand);
    let burn = put(&mut game, player, "Shock", Zone::Hand);
    announce(&mut game, fight, &[Target::Card(ally), Target::Card(foe)]);
    let mut both_fight = game.clone();
    settle(&mut both_fight);
    assert_eq!(both_fight.object_view(ally).zone, Zone::Graveyard);
    assert_eq!(both_fight.object_view(foe).zone, Zone::Exile);

    act(&mut game, Action::Pass);
    cast(&mut game, bounce, Some(Target::Card(ally)));
    settle(&mut game);
    assert_eq!(game.object_view(ally).zone, Zone::Hand);
    assert_eq!(game.object_view(foe).damage, 0);
    cast(&mut game, burn, Some(Target::Card(foe)));
    settle(&mut game);
    assert_eq!(game.object_view(foe).zone, Zone::Exile);
}

#[test]
fn scion_creators_supply_their_printed_counts_and_blisterpod_only_triggers_on_death() {
    let player = Player::P0;
    let enemy = player.other();
    for (name, count) in [
        ("Brood Monitor", 3),
        ("Call the Scions", 2),
        ("Eyeless Watcher", 2),
        ("Brood Butcher", 1),
        ("Catacomb Sifter", 1),
    ] {
        let mut game = scenario(player);
        let spell = put(&mut game, player, name, Zone::Hand);
        cast(&mut game, spell, None);
        settle(&mut game);
        let tokens: Vec<_> = game.controlled_token_ids(player).collect();
        assert_eq!(tokens.len(), count, "{name}");
        for token in tokens {
            assert_eq!(
                game.object_view(token).card,
                Card::from_catalogue_id(15990),
                "{name}"
            );
        }
    }
    let mut game = scenario(player);
    let pod = put(&mut game, player, "Blisterpod", Zone::Battlefield);
    let spell = put(&mut game, player, "Shock", Zone::Hand);
    let bounce = put(&mut game, player, "Boomerang", Zone::Hand);
    let mut bounced = game.clone();
    cast(&mut bounced, bounce, Some(Target::Card(pod)));
    settle(&mut bounced);
    assert_eq!(bounced.object_view(pod).zone, Zone::Hand);
    assert_eq!(bounced.controlled_token_ids(player).count(), 0);
    cast(&mut game, spell, Some(Target::Card(pod)));
    settle(&mut game);
    assert_eq!(game.object_view(pod).zone, Zone::Graveyard);
    let tokens: Vec<_> = game.controlled_token_ids(player).collect();
    assert_eq!(tokens.len(), 1);
    let scion = tokens[0];
    assert_eq!(game.object_view(scion).card, Card::from_catalogue_id(15990));
    game.state.players[player.index()].mana = [0; 6];
    choose(
        &mut game,
        |action| matches!(action, Action::ActivateMana { card, .. } if *card == scion),
    );
    assert!(!game.on_battlefield(scion));
    assert_eq!(game.state.players[player.index()].mana, [0, 0, 0, 0, 0, 1]);
    assert_eq!(game.controlled_token_ids(enemy).count(), 0);
}

#[test]
fn from_beyond_creates_a_scion_on_own_upkeep_and_sacrifices_before_its_eldrazi_search() {
    let player = Player::P0;
    let enemy = player.other();
    let mut game = scenario(player);
    let source = put(&mut game, player, "From Beyond", Zone::Battlefield);
    let eldrazi = put(&mut game, player, "Blisterpod", Zone::Library);
    let wrong = put(&mut game, player, "Grizzly Bears", Zone::Library);
    let mut opposing = scenario(enemy);
    put(&mut opposing, player, "From Beyond", Zone::Battlefield);
    opposing.begin_step(Step::Upkeep);
    opposing.prepare_triggers();
    settle(&mut opposing);
    assert_eq!(opposing.controlled_token_ids(player).count(), 0);

    game.begin_step(Step::Upkeep);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.controlled_token_ids(player).count(), 1);
    let payment = [0, 0, 0, 0, 1, 1];
    game.state.players[player.index()].mana = payment;
    act(
        &mut game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(&mut game, Action::PayCosts { payment });
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    assert!(game.observe(player).search_choice.is_none());
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert!(game.observe(enemy).search_choice.is_none());
    reject(&mut game, Action::ChooseSearch { card: wrong });
    act(&mut game, Action::ChooseSearch { card: eldrazi });
    act(&mut game, Action::FinishSearch);
    settle(&mut game);
    assert_eq!(game.object_view(eldrazi).zone, Zone::Hand);
    assert!(
        game.observe(enemy)
            .known_hand
            .contains(&game.object_ref(eldrazi))
    );
}

#[test]
fn dust_stalker_checks_for_another_colorless_creature_at_each_end_step_and_again_on_resolution() {
    let controller = Player::P1;
    let enemy = controller.other();
    for active in [controller, enemy] {
        let mut game = scenario(active);
        let stalker = put(&mut game, controller, "Dust Stalker", Zone::Battlefield);
        put(&mut game, controller, "Bone Saw", Zone::Battlefield);
        put(&mut game, controller, "Hill Giant", Zone::Battlefield);
        let helper = put(&mut game, controller, "Dimensional Infiltrator", Zone::Hand);
        game.begin_step(Step::End);
        game.prepare_triggers();
        assert_eq!(game.state.stack.len(), 1);

        let mut alone = game.clone();
        settle(&mut alone);
        assert_eq!(alone.object_view(stalker).zone, Zone::Hand);

        if active != controller {
            act(&mut game, Action::Pass);
        }
        cast(&mut game, helper, None);
        settle(&mut game);
        assert_eq!(game.object_view(helper).zone, Zone::Battlefield);
        assert_eq!(game.object_view(stalker).zone, Zone::Battlefield);
        assert!(game.keywords(stalker).contains(Keywords::HASTE));
    }
}

#[test]
fn herald_discounts_its_devoid_spells_without_waiving_explicit_colorless_mana() {
    let player = Player::P0;
    let enemy = player.other();
    let mut game = scenario(player);
    put(&mut game, player, "Herald of Kozilek", Zone::Battlefield);
    let [drone, colored, needs_colorless] = ["Stalking Drone", "Grizzly Bears", "Matter Reshaper"]
        .map(|name| put(&mut game, player, name, Zone::Hand));
    game.state.players[player.index()].mana = [0, 0, 0, 0, 1, 0];
    reject(&mut game, Action::AnnounceCast { card: colored });
    let mut discounted = game.clone();
    cast(&mut discounted, drone, None);
    settle(&mut discounted);
    assert!(discounted.on_battlefield(drone));
    assert_eq!(discounted.object_view(drone).colors, 0);

    game.state.players[player.index()].mana = [0, 0, 0, 0, 2, 0];
    reject(
        &mut game,
        Action::AnnounceCast {
            card: needs_colorless,
        },
    );
    game.state.players[player.index()].mana = [0, 0, 0, 0, 1, 1];
    cast(&mut game, needs_colorless, None);
    settle(&mut game);
    assert!(game.on_battlefield(needs_colorless));

    let mut opposing = scenario(enemy);
    put(
        &mut opposing,
        player,
        "Herald of Kozilek",
        Zone::Battlefield,
    );
    let drone = put(&mut opposing, enemy, "Stalking Drone", Zone::Hand);
    opposing.state.players[enemy.index()].mana = [0, 0, 0, 0, 1, 0];
    reject(&mut opposing, Action::AnnounceCast { card: drone });
}

#[test]
fn forerunner_grants_haste_to_an_opposing_colorless_creature_until_cleanup() {
    let player = Player::P0;
    let enemy = player.other();
    let mut game = scenario(player);
    let forerunner = put(
        &mut game,
        player,
        "Forerunner of Slaughter",
        Zone::Battlefield,
    );
    let colored = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let devoid = put(&mut game, enemy, "Stalking Drone", Zone::Battlefield);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: forerunner,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(colored),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(devoid),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert!(game.keywords(devoid).contains(Keywords::HASTE));
    game.finish_cleanup();
    assert!(!game.keywords(devoid).contains(Keywords::HASTE));
}

#[test]
fn catacomb_sifter_scries_when_its_scion_dies_and_keeps_that_choice_private() {
    let player = Player::P0;
    let enemy = player.other();
    let mut game = scenario(player);
    let sifter = put(&mut game, player, "Catacomb Sifter", Zone::Hand);
    let first = put(&mut game, player, "Mountain", Zone::Library);
    let shown = put(&mut game, player, "Island", Zone::Library);
    cast(&mut game, sifter, None);
    settle(&mut game);
    let scion = game.controlled_token_ids(player).next().unwrap();
    act(
        &mut game,
        Action::ActivateMana {
            card: scion,
            ability: 0,
            payment: [0; 6],
            counter_payment: Counters::default(),
            production: [0, 0, 0, 0, 0, 1],
        },
    );
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert!(game.observe(enemy).library_selection.is_none());
    let choice = Action::ArrangeLibrary {
        card: shown,
        destination: LibraryDestination::Bottom,
    };
    act(&mut game, choice);
    settle(&mut game);
    let library = &game.state.players[player.index()].library;
    assert_eq!(library.first(), Some(&shown));
    assert_eq!(library.last(), Some(&first));
    assert!(game.observe(enemy).zone_reveals.is_empty());
}

#[test]
fn brood_butcher_can_sacrifice_itself_as_part_of_bg_to_shrink_another_creature() {
    let player = Player::P0;
    let enemy = player.other();
    let mut game = scenario(player);
    let butcher = put(&mut game, player, "Brood Butcher", Zone::Battlefield);
    let bear = put(&mut game, enemy, "Grizzly Bears", Zone::Battlefield);
    let payment = [0, 0, 1, 0, 1, 0];
    game.state.players[player.index()].mana = payment;
    act(
        &mut game,
        Action::AnnounceActivate {
            card: butcher,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(bear),
        },
    );
    let source = game.object_ref(butcher);
    act(&mut game, Action::ChooseAdditionalCost { object: source });
    act(&mut game, Action::PayCosts { payment });
    assert_eq!(game.object_view(butcher).zone, Zone::Graveyard);
    assert_eq!(stats(&game, bear), (2, 2));
    settle(&mut game);
    assert_eq!(game.object_view(bear).zone, Zone::Graveyard);
}

#[test]
fn fathom_feeder_ingests_combat_damage_to_a_player_and_the_paid_ability_draws_then_exiles() {
    let player = Player::P0;
    let enemy = player.other();
    let mut game = scenario(player);
    let feeder = put(&mut game, player, "Fathom Feeder", Zone::Battlefield);
    let first = put(&mut game, enemy, "Mountain", Zone::Library);
    let top = put(&mut game, enemy, "Swamp", Zone::Library);
    let chandra = put(&mut game, enemy, "Chandra, Flamecaller", Zone::Battlefield);
    game.add_counter(chandra, CounterKind::Loyalty, 4);
    assert!(game.keywords(feeder).contains(Keywords::DEATHTOUCH));
    assert_eq!(game.object_view(feeder).colors, 0);

    game.begin_step(Step::BeginCombat);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    for planeswalker in [true, false] {
        let mut combat = game.clone();
        let attack = if planeswalker {
            Action::AttackPlaneswalker {
                card: feeder,
                defender: combat.object_ref(chandra),
            }
        } else {
            Action::Attack { card: feeder }
        };
        act(&mut combat, attack);
        act(&mut combat, Action::FinishAttackers);
        act(&mut combat, Action::Pass);
        act(&mut combat, Action::Pass);
        act(&mut combat, Action::FinishBlockers);
        act(&mut combat, Action::Pass);
        act(&mut combat, Action::Pass);
        settle(&mut combat);
        let expected = if planeswalker {
            Zone::Library
        } else {
            Zone::Exile
        };
        assert_eq!(combat.object_view(top).zone, expected);
        assert_eq!(combat.object_view(first).zone, Zone::Library);
        let life = if planeswalker { 20 } else { 19 };
        assert_eq!(combat.state.players[enemy.index()].life, life);
        assert_eq!(
            combat.counter_count(chandra, CounterKind::Loyalty),
            if planeswalker { 3 } else { 4 },
        );
    }

    let mut ability = scenario(player);
    let feeder = put(&mut ability, player, "Fathom Feeder", Zone::Battlefield);
    let own_top = put(&mut ability, player, "Forest", Zone::Library);
    let top = put(&mut ability, enemy, "Swamp", Zone::Library);
    let payment = [0, 1, 1, 0, 0, 3];
    ability.state.players[player.index()].mana = payment;
    act(
        &mut ability,
        Action::AnnounceActivate {
            card: feeder,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(&mut ability, Action::PayCosts { payment });
    assert_eq!(ability.object_view(own_top).zone, Zone::Library);
    assert_eq!(ability.object_view(top).zone, Zone::Library);
    settle(&mut ability);
    assert_eq!(ability.object_view(own_top).zone, Zone::Hand);
    assert_eq!(ability.object_view(top).zone, Zone::Exile);
}
