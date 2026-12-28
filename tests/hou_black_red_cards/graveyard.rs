use super::*;

fn phase(game: &mut Game, step: Step) {
    game.begin_step(step);
    game.give_priority();
    game.prepare_triggers();
}

fn cycling(game: &mut Game, card: CardId, ability: u16) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
    pay(game);
}

fn target(game: &mut Game, card: CardId) {
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(card),
        },
    );
}

#[test]
fn demon_size_tracks_its_graveyard_and_upkeep_can_sacrifice_another_creature() {
    let mut game = scenario(Q);
    let source = put(&mut game, P, "Apocalypse Demon", Zone::Battlefield);
    let payer = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    put(&mut game, P, "Forest", Zone::Graveyard);
    for _ in 0..2 {
        put(&mut game, Q, "Island", Zone::Graveyard);
    }
    assert_eq!(stats(&game, source), (1, 1));
    let exact = game.object_ref(source);
    game.change_controller(exact, Q);
    assert_eq!(stats(&game, source), (2, 2));
    assert!(game.object_view(source).keywords.contains(Keywords::FLYING));
    phase(&mut game, Step::Upkeep);
    pass_pair(&mut game);
    reject(&mut game, Action::ChooseAdditionalCost { object: exact });
    let mut decline = game.clone();
    act(&mut decline, Action::DeclineResolutionMana);
    assert!(decline.object_view(source).tapped);
    let object = game.object_ref(payer);
    act(&mut game, Action::ChooseAdditionalCost { object });
    act(&mut game, Action::PayResolutionMana { payment: [0; 6] });
    assert!(!game.object_view(source).tapped);
    assert_eq!(game.object_view(payer).zone, Zone::Graveyard);
    assert_eq!(stats(&game, source), (3, 3));
}

#[test]
fn claim_and_fame_use_exact_faces_from_hand_and_graveyard() {
    let mut game = scenario(P);
    let physical = put(&mut game, P, "Claim // Fame", Zone::Hand);
    let creature = put(&mut game, P, "Grizzly Bears", Zone::Graveyard);
    let too_large = put(&mut game, P, "Hill Giant", Zone::Graveyard);
    let opponent_card = put(&mut game, Q, "Grizzly Bears", Zone::Graveyard);
    let split = |half| Action::AnnounceSplit {
        card: physical,
        half,
        method: CastMethod::Normal,
        flash_surcharge: false,
    };
    assert_eq!(game.object_mana_value(physical), 3);
    reject(&mut game, split(SplitHalf::Right));
    act(&mut game, split(SplitHalf::Left));
    for card in [too_large, opponent_card] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    target(&mut game, creature);
    pay(&mut game);
    assert_eq!(game.state.stack.last().unwrap().mana_value(), 1);
    settle(&mut game);
    assert!(game.on_battlefield(creature));
    assert_eq!(game.object_view(physical).zone, Zone::Graveyard);
    reject(&mut game, split(SplitHalf::Left));
    act(&mut game, split(SplitHalf::Right));
    target(&mut game, creature);
    pay(&mut game);
    assert_eq!(game.state.stack.last().unwrap().mana_value(), 2);
    settle(&mut game);
    assert_eq!(game.object_view(physical).zone, Zone::Exile);
    assert_eq!(stats(&game, creature), (4, 2));
    assert!(
        game.object_view(creature)
            .keywords
            .contains(Keywords::HASTE)
    );
    combat(&mut game);
    act(&mut game, Action::Attack { card: creature });
}

#[test]
fn cerodon_strangler_and_camel_check_deserts_at_trigger_and_resolution() {
    let desert_name = "Desert of the Fervent";
    let mut game = scenario(P);
    let cerodon = put(&mut game, P, "Gilded Cerodon", Zone::Battlefield);
    let blocker = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    put(&mut game, Q, desert_name, Zone::Battlefield);
    let owned = put(&mut game, P, desert_name, Zone::Battlefield);
    combat(&mut game);
    act(&mut game, Action::Attack { card: cerodon });
    act(&mut game, Action::FinishAttackers);
    target(&mut game, blocker);
    let mut lose = game.clone();
    lose.move_object(owned, Zone::Exile);
    settle(&mut lose);
    pass_pair(&mut lose);
    act(
        &mut lose,
        Action::Block {
            blocker,
            attacker: cerodon,
        },
    );
    game.move_object(owned, Zone::Graveyard);
    settle(&mut game);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::Block {
            blocker,
            attacker: cerodon,
        },
    );

    let mut game = scenario(P);
    let strangler = put(&mut game, P, "Sand Strangler", Zone::Hand);
    let victim = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    put(&mut game, P, desert_name, Zone::Graveyard);
    cast(&mut game, strangler, None);
    pass_pair(&mut game);
    target(&mut game, victim);
    pass_pair(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    assert!(decline.on_battlefield(victim));
    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);

    let mut game = scenario(P);
    let camel = put(&mut game, P, "Wretched Camel", Zone::Battlefield);
    let shock = put(&mut game, P, "Shock", Zone::Hand);
    let discard = put(&mut game, Q, "Island", Zone::Hand);
    put(&mut game, P, desert_name, Zone::Graveyard);
    cast(&mut game, shock, Some(Target::Card(camel)));
    pass_pair(&mut game);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(Q));
    act(&mut game, Action::Discard { card: discard });
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
}

#[test]
fn survivor_observes_cycling_once_and_ignores_opponent_discards() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Grisly Survivor", Zone::Battlefield);
    let cycle = put(&mut game, P, "Desert of the Fervent", Zone::Hand);
    let foreign = put(&mut game, Q, "Desert of the Fervent", Zone::Hand);
    cycling(&mut game, cycle, 1);
    assert_eq!(game.state.stack.len(), 2);
    settle(&mut game);
    assert_eq!(stats(&game, source), (4, 3));
    act(&mut game, Action::Pass);
    cycling(&mut game, foreign, 1);
    assert_eq!(game.state.stack.len(), 1);
    settle(&mut game);
    assert_eq!(stats(&game, source), (4, 3));
    next_turn(&mut game);
    assert_eq!(stats(&game, source), (2, 3));
}

#[test]
fn scorpion_god_draws_per_counter_bearing_death_and_returns_at_next_end() {
    let mut game = scenario(P);
    let god = put(&mut game, P, "The Scorpion God", Zone::Battlefield);
    let creature = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let history = put(&mut game, P, "Bontu's Last Reckoning", Zone::Hand);
    let clean = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: god,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(god),
        },
    );
    target(&mut game, creature);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(creature, CounterKind::MinusOne), 1);
    game.add_counter(god, CounterKind::MinusOne, 1);
    cast(&mut game, history, None);
    pass_pair(&mut game);
    for _ in 0..3 {
        if !matches!(game.state.pending, Pending::OrderTriggers { .. }) {
            break;
        }
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    assert_eq!(game.state.stack.len(), 3);
    settle(&mut game);
    assert_eq!(game.object_view(god).zone, Zone::Graveyard);
    assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
    assert_eq!(game.object_view(clean).zone, Zone::Graveyard);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 2);
    let mut moved = game.clone();
    moved.move_object(god, Zone::Exile);
    moved.move_object(god, Zone::Graveyard);
    phase(&mut moved, Step::End);
    settle(&mut moved);
    assert_eq!(moved.object_view(god).zone, Zone::Graveyard);
    phase(&mut game, Step::End);
    settle(&mut game);
    assert_eq!(game.object_view(god).zone, Zone::Hand);
}

#[test]
fn vile_manifestation_counts_owned_cycling_including_landcycling() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Vile Manifestation", Zone::Battlefield);
    let cycle = put(&mut game, P, "Vile Manifestation", Zone::Hand);
    let typecycling = put(&mut game, P, "Ash Barrens", Zone::Graveyard);
    put(&mut game, Q, "Ash Barrens", Zone::Graveyard);
    put(&mut game, P, "Forest", Zone::Graveyard);
    assert_eq!(stats(&game, source), (1, 4));
    cycling(&mut game, cycle, 0);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
    assert_eq!(stats(&game, source), (2, 4));
    game.move_object(typecycling, Zone::Exile);
    assert_eq!(stats(&game, source), (1, 4));
}
