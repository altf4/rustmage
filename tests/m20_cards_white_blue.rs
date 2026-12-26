//! Original white and blue Core Set 2020 cards through their printed rules.
use crate::support::*;
use rustmage::PaidCastOrigin;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn pay_if_pending(game: &mut Game) {
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn activate_without_targets(game: &mut Game, source: CardId, ability: u16) {
    act(
        game,
        Action::AnnounceActivate {
            card: source,
            ability,
            counter_payment: Counters::default(),
        },
    );
    pay_if_pending(game);
}

fn ordered_clause(game: &mut Game, clause: CastCostClause) {
    let player = game.actor().unwrap();
    let index = game
        .observe(player)
        .cast_costs
        .unwrap()
        .clauses
        .iter()
        .position(|row| row.clause == clause && !row.paid)
        .unwrap();
    act(
        game,
        Action::ChooseCastCost {
            clause: index as u16,
        },
    );
}

#[test]
fn sephara_pays_for_one_route_and_protects_only_other_controlled_flyers() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    game.state.players[player.index()].mana = [1, 0, 0, 0, 0, 0];
    let sephara = put(&mut game, player, "Sephara, Sky's Blade", Zone::Hand);
    let mut flyers = [(); 4].map(|()| put(&mut game, player, "Healer's Hawk", Zone::Battlefield));
    game.state.objects[flyers[0] as usize].summoning_sick = true;
    let tapped = flyers[3];
    game.state.objects[tapped as usize].tapped = true;
    let grounded = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, opponent, "Healer's Hawk", Zone::Battlefield);
    let alternative = Action::AnnouncePrintedManaAlternative {
        object: game.object_ref(sephara),
        face: CastFace::Normal,
        cost: ManaCost {
            colored: [1, 0, 0, 0, 0, 0],
            generic: 0,
        },
        flash_surcharge: false,
        origin: PaidCastOrigin::Ordinary,
    };
    reject(&mut game, alternative.clone());

    let mut normal = game.clone();
    normal.state.players[player.index()].mana = [3, 0, 0, 0, 0, 4];
    cast(&mut normal, sephara, None);
    settle(&mut normal);
    for &id in &flyers[..3] {
        assert!(!normal.object_view(id).tapped);
    }
    assert_eq!(normal.object_view(sephara).zone, Zone::Battlefield);
    assert!(
        normal
            .keywords(flyers[0])
            .contains(Keywords::INDESTRUCTIBLE)
    );

    flyers[3] = put(&mut game, player, "Healer's Hawk", Zone::Battlefield);
    game.increase_spell_generic_cost_this_turn(player, 1);
    reject(&mut game, alternative.clone());
    game.state.players[player.index()].mana[5] = 1;
    act(&mut game, alternative);
    act(&mut game, Action::BeginOrderedCosts);
    ordered_clause(&mut game, CastCostClause::Mana);
    pay(&mut game);
    ordered_clause(&mut game, CastCostClause::Additional);
    for id in [enemy, grounded, tapped] {
        let object = game.object_ref(id);
        reject(&mut game, Action::ChooseAdditionalCost { object });
    }
    for (index, id) in flyers.into_iter().enumerate() {
        let object = game.object_ref(id);
        let tap = Action::ChooseAdditionalCost { object };
        act(&mut game, tap.clone());
        if index == 0 {
            reject(&mut game, tap);
        }
    }
    settle(&mut game);
    assert!(
        game.keywords(sephara)
            .contains(Keywords::FLYING.union(Keywords::LIFELINK))
    );
    for id in flyers {
        assert!(game.object_view(id).tapped);
        assert!(game.keywords(id).contains(Keywords::INDESTRUCTIBLE));
    }
    for id in [sephara, grounded, enemy] {
        assert!(!game.keywords(id).contains(Keywords::INDESTRUCTIBLE));
    }
}

#[test]
fn cavalier_of_gales_reorders_hand_then_uses_its_owner_library_and_controllers_scry() {
    let owner = Player::P0;
    let controller = owner.other();
    let mut game = scenario(owner);
    let cavalier = put(&mut game, owner, "Cavalier of Gales", Zone::Hand);
    let shock = put(&mut game, owner, "Shock", Zone::Hand);
    let island = put(&mut game, owner, "Island", Zone::Hand);
    let murder = put(&mut game, owner, "Murder", Zone::Hand);
    cast(&mut game, cavalier, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    assert_eq!(game.state.players[owner.index()].cards_drawn_this_turn, 3);
    assert!(game.observe(controller).effect_choice.is_none());
    assert!(
        game.observe(owner)
            .effect_choice
            .unwrap()
            .candidates
            .contains(&game.object_ref(shock))
    );
    for id in [island, shock] {
        let object = game.object_ref(id);
        act(&mut game, Action::Sacrifice { object });
    }
    assert_eq!(
        game.state.players[owner.index()].library.last(),
        Some(&shock)
    );
    assert_eq!(game.object_view(island).zone, Zone::Library);
    game.record_control(game.object_ref(cavalier), controller, None);
    cast(&mut game, murder, Some(Target::Card(cavalier)));
    pass_pair(&mut game);
    assert_eq!(game.object_view(cavalier).zone, Zone::Graveyard);
    assert_eq!(game.state.stack.last().unwrap().controller, controller);

    for stale in [false, true] {
        let mut branch = game.clone();
        if stale {
            branch.move_object(cavalier, Zone::Exile);
        }
        let controller_library = branch.state.players[controller.index()].library.clone();
        let mut expected = branch.clone();
        if !stale {
            expected.move_object(cavalier, Zone::Library);
        }
        expected.shuffle_library_cards(owner);
        pass_pair(&mut branch);
        assert_eq!(
            branch.state.players[owner.index()].library,
            expected.state.players[owner.index()].library,
        );
        assert_eq!(branch.state.rng, expected.state.rng);
        assert_eq!(
            branch.object_view(cavalier).zone,
            if stale { Zone::Exile } else { Zone::Library },
        );
        assert!(branch.observe(owner).library_choice.is_none());
        let view = branch.observe(controller).library_choice.unwrap();
        assert_eq!(
            view.remaining
                .iter()
                .map(|card| card.id)
                .collect::<Vec<_>>(),
            controller_library
                .iter()
                .rev()
                .take(2)
                .copied()
                .collect::<Vec<_>>(),
        );
        for card in view.remaining {
            act(
                &mut branch,
                Action::ArrangeLibrary {
                    card: card.id,
                    destination: LibraryDestination::Top,
                },
            );
        }
        settle(&mut branch);
    }
}

#[test]
fn flood_of_tears_counts_controlled_nontokens_and_can_deploy_a_returned_permanent() {
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let flood = put(&mut game, player, "Flood of Tears", Zone::Hand);
    let own = [
        put(&mut game, player, "Grizzly Bears", Zone::Battlefield),
        put(&mut game, player, "Bear Cub", Zone::Battlefield),
        put(&mut game, player, "Short Bow", Zone::Battlefield),
    ];
    let stolen = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let opponent_permanent = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let land = put(&mut game, player, "Forest", Zone::Battlefield);
    let hand_land = put(&mut game, player, "Forest", Zone::Hand);
    let instant = put(&mut game, player, "Opt", Zone::Hand);
    let token = game.state.objects.len() as CardId;
    game.create_tokens(player, Card::from_catalogue_id(5318), 1, false);
    let mut three = game.clone();
    cast(&mut three, flood, None);
    settle(&mut three);
    assert!(three.observe(player).hand_choice.is_none());
    assert_eq!(three.object_view(own[2]).zone, Zone::Hand);

    game.record_control(game.object_ref(stolen), player, None);
    cast(&mut game, flood, None);
    pass_pair(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Battlefield);
    assert!(!game.on_battlefield(token));
    for id in own.into_iter().chain([stolen, opponent_permanent]) {
        assert_eq!(game.object_view(id).zone, Zone::Hand);
    }
    assert_eq!(game.object_view(stolen).controller, opponent);
    assert!(game.observe(opponent).hand_choice.is_none());
    let prompt = game.observe(player).hand_choice.unwrap();
    let returned = game.object_ref(own[2]);
    assert!(prompt.candidates.contains(&returned));
    assert!(prompt.candidates.contains(&game.object_ref(hand_land)));
    assert!(!prompt.candidates.contains(&game.object_ref(instant)));
    assert!(!prompt.candidates.contains(&game.object_ref(stolen)));

    let choice = Action::ChooseHandCard {
        object: Some(returned),
    };
    let snapshot = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == choice)
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    act(&mut game, choice);
    settle(&mut game);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.object_view(own[2]).zone, Zone::Battlefield);

    game.restore(&snapshot).unwrap();
    act(&mut game, Action::ChooseHandCard { object: None });
    settle(&mut game);
    assert_eq!(game.object_view(own[2]).zone, Zone::Hand);
}

#[test]
fn masterful_replication_preserves_its_frozen_copy_through_source_removal_and_cleanup() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let replication = put(&mut game, player, "Masterful Replication", Zone::Hand);
    let blueprint = put(&mut game, player, "Gingerbrute", Zone::Battlefield);
    let equipment = put(&mut game, player, "Short Bow", Zone::Battlefield);
    let bearer = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let foreign = put(&mut game, opponent, "Short Bow", Zone::Battlefield);
    assert!(game.attach_equipment(game.object_ref(equipment), game.object_ref(bearer)));
    let treasure = game.state.objects.len() as CardId;
    game.create_tokens(player, Card::from_catalogue_id(5302), 1, false);

    act(&mut game, Action::AnnounceCast { card: replication });
    let mut token_mode = game.clone();
    act(&mut token_mode, Action::ChooseMode { mode: 0 });
    pay(&mut token_mode);
    settle(&mut token_mode);
    let golems: Vec<_> = token_mode
        .state
        .objects
        .iter()
        .enumerate()
        .filter(|(_, object)| {
            object.card == Card::from_catalogue_id(5273) && object.zone == Zone::Battlefield
        })
        .map(|(id, _)| token_mode.object_view(id as CardId))
        .collect();
    assert_eq!(golems.len(), 2);
    for golem in golems {
        assert!(golem.is_token() && golem.has_subtype("Golem"));
        assert_eq!((golem.power, golem.toughness), (3, 3));
    }

    act(&mut game, Action::ChooseMode { mode: 1 });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(foreign),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(blueprint),
        },
    );
    pay(&mut game);
    settle(&mut game);
    for id in [equipment, treasure] {
        assert_eq!(game.object_view(id).name(), "Gingerbrute");
    }
    assert!(game.object_view(treasure).is_token());
    assert!(!game.object_view(equipment).is_token());
    assert!(game.object_view(equipment).attached_to.is_none());
    assert_eq!(game.object_view(foreign).name(), "Short Bow");
    game.move_object(blueprint, Zone::Exile);
    assert_eq!(game.object_view(equipment).name(), "Gingerbrute");
    game.state.step = Step::End;
    pass_pair(&mut game);
    assert_eq!(game.object_view(equipment).name(), "Short Bow");
    assert_eq!(
        game.object_view(treasure).card,
        Card::from_catalogue_id(5302)
    );
    assert!(game.object_view(equipment).attached_to.is_none());
}

#[test]
fn ancestral_blade_must_attach_to_one_of_the_soldiers_it_actually_created() {
    let player = Player::P1;
    let mut game = scenario(player);
    put(&mut game, player, "Doubling Season", Zone::Battlefield);
    let unrelated = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let blade = put(&mut game, player, "Ancestral Blade", Zone::Hand);
    cast(&mut game, blade, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    let soldiers: Vec<_> = game
        .state
        .objects
        .iter()
        .enumerate()
        .filter_map(|(id, object)| {
            (object.card == Card::from_catalogue_id(5318) && object.zone == Zone::Battlefield)
                .then_some(id as CardId)
        })
        .collect();
    assert_eq!(soldiers.len(), 2);
    let bad = game.object_ref(unrelated);
    reject(&mut game, Action::ChooseCreatedToken { object: bad });
    let object = game.object_ref(soldiers[1]);
    act(&mut game, Action::ChooseCreatedToken { object });
    settle(&mut game);
    assert_eq!(game.object_view(blade).attached_to, Some(object));
    assert_eq!(stats(&game, soldiers[0]), (1, 1));
    assert_eq!(stats(&game, soldiers[1]), (2, 2));
    assert_eq!(stats(&game, unrelated), (2, 2));
}

#[test]
fn agent_of_treachery_retains_control_and_rechecks_its_owned_permanent_threshold() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let agent = put(&mut game, player, "Agent of Treachery", Zone::Hand);
    let forest = put(&mut game, opponent, "Forest", Zone::Battlefield);
    let creature = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let artifact = put(&mut game, opponent, "Short Bow", Zone::Battlefield);
    let own = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    game.record_fixed_control_batch([
        (game.object_ref(forest), player),
        (game.object_ref(creature), player),
        (game.object_ref(own), opponent),
    ]);
    cast(&mut game, agent, None);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(artifact),
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(artifact).controller, player);

    let forest_ref = game.object_ref(forest);
    game.state.step = Step::Main2;
    let mut no_trigger = game.clone();
    no_trigger.record_control(forest_ref, opponent, None);
    pass_pair(&mut no_trigger);
    assert_eq!(no_trigger.state.step, Step::End);
    assert!(no_trigger.state.stack.is_empty());
    assert_eq!(no_trigger.hand_count(player), 0);

    pass_pair(&mut game);
    assert_eq!(game.state.step, Step::End);
    assert_eq!(game.state.stack.len(), 1);
    let mut fail_recheck = game.clone();
    fail_recheck.record_control(forest_ref, opponent, None);
    settle(&mut fail_recheck);
    assert_eq!(fail_recheck.hand_count(player), 0);

    game.move_object(agent, Zone::Exile);
    settle(&mut game);
    assert_eq!(game.object_view(artifact).controller, player);
    assert_eq!(game.hand_count(player), 3);
    assert_eq!(game.hand_count(opponent), 0);
}

#[test]
fn mu_yanling_emblem_gives_its_controllers_islands_a_stack_using_draw_ability() {
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let mu = put(
        &mut game,
        player,
        "Mu Yanling, Sky Dancer",
        Zone::Battlefield,
    );
    let island = put(&mut game, player, "Island", Zone::Battlefield);
    let dual = put(&mut game, player, "Hallowed Fountain", Zone::Battlefield);
    let plains = put(&mut game, player, "Plains", Zone::Battlefield);
    let opposing_island = put(&mut game, opponent, "Island", Zone::Battlefield);
    game.add_counter(mu, CounterKind::Loyalty, 8);
    activate_without_targets(&mut game, mu, 2);
    settle(&mut game);
    assert_eq!(game.object_view(mu).zone, Zone::Graveyard);
    let emblem = game
        .state
        .objects
        .iter()
        .enumerate()
        .find(|(_, object)| {
            object.card == Card::from_catalogue_id(10917) && object.zone == Zone::Command
        })
        .map(|(id, object)| {
            assert_eq!((object.owner, object.controller), (player, player));
            game.object_ref(id as CardId)
        })
        .unwrap();

    let illegal = [game.object_ref(plains), game.object_ref(opposing_island)];
    assert!(!game.legal_actions().iter().any(|action| {
        matches!(action, Action::AnnounceSubtypeGrant { source, .. } if illegal.contains(source))
    }));
    for (count, id) in [island, dual].into_iter().enumerate() {
        let land = game.object_ref(id);
        act(
            &mut game,
            Action::AnnounceSubtypeGrant {
                source: land,
                grantor: emblem,
                ability: 0,
            },
        );
        pay_if_pending(&mut game);
        assert!(game.object_view(id).tapped);
        assert_eq!(game.hand_count(player), count);
        assert!(matches!(
            game.state.stack.last().unwrap().kind,
            StackKind::ActivatedAbility { .. }
        ));
        settle(&mut game);
        assert_eq!(game.hand_count(player), count + 1);
    }
}
