//! Played selection, payment, animation and release-printed trigger cases.
use super::*;

fn activation(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn pay_if_due(game: &mut Game) {
    if game
        .legal_actions()
        .iter()
        .any(|action| matches!(action, Action::PayCosts { .. }))
    {
        pay(game);
    }
}

#[test]
fn dinosaur_knight_counts_its_dinosaur_permanents_and_uses_the_actual_dealer() {
    let player = Player::P0;
    let mut game = scenario(player);
    let knight = cast_named(&mut game, player, "Huatli, Dinosaur Knight", None);
    settle(&mut game);
    let dinosaur = put(&mut game, player, "Grazing Whiptail", Zone::Battlefield);
    let kindred = put(&mut game, player, "Firdoch Core", Zone::Battlefield);
    let rival = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);

    let mut counters = game.clone();
    act(&mut counters, activation(knight, 0));
    target(&mut counters, Target::Card(kindred));
    pay_if_due(&mut counters);
    settle(&mut counters);
    assert_eq!(counters.counter_count(kindred, CounterKind::PlusOne), 2);
    assert_eq!(counters.counter_count(knight, CounterKind::Loyalty), 6);

    let mut power = game.clone();
    act(&mut power, activation(knight, 1));
    act(
        &mut power,
        Action::ChooseTarget {
            target: Target::Card(dinosaur),
        },
    );
    target(&mut power, Target::Card(rival));
    pay_if_due(&mut power);
    settle(&mut power);
    assert_eq!(power.object_view(rival).zone, Zone::Graveyard);
    assert_eq!(power.object_view(dinosaur).damage, 0);
    assert!(
        power
            .observe(player)
            .permanent_damage_history
            .iter()
            .any(|hit| { hit.source == power.object_ref(dinosaur) && hit.recipient.card == rival })
    );

    game.add_counter(knight, CounterKind::Loyalty, 3);
    act(&mut game, activation(knight, 2));
    pay_if_due(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, dinosaur), (7, 8));
    let future = cast_named(&mut game, player, "Colossal Dreadmaw", None);
    settle(&mut game);
    assert_eq!(stats(&game, future), (6, 6));
}

#[test]
fn savage_stomp_discounts_the_selected_dinosaur_and_can_keep_only_its_counter() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let dinosaur = put(&mut game, player, "Colossal Dreadmaw", Zone::Battlefield);
    let cub = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut game, player, "Savage Stomp", Zone::Hand);
    game.state.players[player.index()].mana = [0, 0, 0, 0, 1, 0];
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(cub),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(dinosaur),
        },
    );
    target(&mut game, Target::Card(enemy));
    pay(&mut game);

    let mut single_group = game.clone();
    act(&mut single_group, Action::Pass);
    cast_named(
        &mut single_group,
        opponent,
        "Disperse",
        Some(Target::Card(enemy)),
    );
    settle(&mut single_group);
    assert_eq!(single_group.object_view(enemy).zone, Zone::Hand);
    assert_eq!(
        single_group.counter_count(dinosaur, CounterKind::PlusOne),
        1
    );
    assert_eq!(single_group.object_view(dinosaur).damage, 0);

    settle(&mut game);
    assert_eq!(game.counter_count(dinosaur, CounterKind::PlusOne), 1);
    assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);
    assert_eq!(game.object_view(dinosaur).damage, 3);
}

#[test]
fn shapers_place_counters_on_targets_and_remove_an_own_counter_as_a_cost() {
    let player = Player::P0;
    let mut game = scenario(player);
    let source = cast_named(&mut game, player, "Shapers of Nature", None);
    settle(&mut game);
    let rival = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let own = put(&mut game, player, "Grazing Whiptail", Zone::Battlefield);
    reject(&mut game, activation(source, 1));

    act(&mut game, activation(source, 0));
    target(&mut game, Target::Card(rival));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(rival, CounterKind::PlusOne), 1);
    reject(&mut game, activation(source, 1));

    act(&mut game, activation(source, 0));
    target(&mut game, Target::Card(own));
    pay(&mut game);
    settle(&mut game);
    act(&mut game, activation(source, 1));
    let choice = |game: &Game, card| Action::ChooseCreatureCounterCost {
        object: game.object_ref(card),
        counter: CounterKind::PlusOne,
    };
    let bad = choice(&game, rival);
    reject(&mut game, bad);
    let good = choice(&game, own);
    act(&mut game, good);
    pay(&mut game);
    assert_eq!(game.counter_count(own, CounterKind::PlusOne), 0);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
}

#[test]
fn sanctuary_may_draw_before_the_opposing_targeted_spell_resolves() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let cub = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    cast_named(&mut game, player, "Shapers' Sanctuary", None);
    settle(&mut game);
    let drawn = put(&mut game, player, "Forest", Zone::Library);
    cast_named(&mut game, player, "Giant Growth", Some(Target::Card(cub)));
    settle(&mut game);
    assert_eq!(game.object_view(drawn).zone, Zone::Library);
    let other = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    act(&mut game, Action::Pass);
    let strike = cast_named(
        &mut game,
        opponent,
        "Lightning Strike",
        Some(Target::Card(other)),
    );
    pass_pair(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert_eq!(decline.object_view(drawn).zone, Zone::Library);
    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.object_view(strike).zone, Zone::Stack);
    assert_eq!(game.object_view(drawn).zone, Zone::Hand);
    settle(&mut game);
    assert_eq!(game.object_view(other).zone, Zone::Graveyard);
}

#[test]
fn mount_finds_only_dinosaur_knight_and_a_graveyard_search_does_not_shuffle() {
    let player = Player::P0;
    let mut game = scenario(player);
    let correct = put(
        &mut game,
        player,
        "Huatli, Dinosaur Knight",
        Zone::Graveyard,
    );
    let wrong = put(&mut game, player, "Huatli, Warrior Poet", Zone::Graveyard);
    let before = game.state.players[player.index()].library.clone();
    let mount = cast_named(&mut game, player, "Sun-Blessed Mount", None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::ChooseSearchZones {
            library: false,
            graveyard: true,
        },
    );
    reject(&mut game, Action::ChooseSearch { card: wrong });
    act(&mut game, Action::ChooseSearch { card: correct });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    settle(&mut game);
    assert_eq!(stats(&game, mount), (4, 4));
    assert_eq!(game.state.players[player.index()].library, before);
    assert_eq!(game.object_view(correct).zone, Zone::Hand);
    assert!(
        game.observe(player.other())
            .known_hand
            .contains(&game.object_ref(correct))
    );
}

#[test]
fn rebirth_draws_for_the_caster_and_returns_the_dead_card_to_its_owner() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let subject = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let drawn = put(&mut game, player, "Forest", Zone::Library);
    cast_named(
        &mut game,
        player,
        "Verdant Rebirth",
        Some(Target::Card(subject)),
    );
    settle(&mut game);
    assert_eq!(game.object_view(drawn).zone, Zone::Hand);

    let mut exiled = game.clone();
    cast_named(
        &mut exiled,
        player,
        "Scorching Dragonfire",
        Some(Target::Card(subject)),
    );
    settle(&mut exiled);
    assert_eq!(exiled.object_view(subject).zone, Zone::Exile);

    cast_named(&mut game, player, "Murder", Some(Target::Card(subject)));
    settle(&mut game);
    assert_eq!(game.object_view(subject).owner, opponent);
    assert_eq!(game.object_view(subject).zone, Zone::Hand);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    assert_eq!(
        game.state.players[opponent.index()].cards_drawn_this_turn,
        0
    );
}

#[test]
fn avatar_gains_for_itself_and_reads_the_exact_entrants_toughness() {
    let player = Player::P0;
    let mut game = scenario(player);
    let avatar = cast_named(&mut game, player, "Verdant Sun's Avatar", None);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 25);
    assert_eq!(stats(&game, avatar), (5, 5));
    let entrant = cast_named(&mut game, player, "Bear Cub", None);
    pass_pair(&mut game);
    cast_named(
        &mut game,
        player,
        "Giant Growth",
        Some(Target::Card(entrant)),
    );
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 30);
}

#[test]
fn vona_can_destroy_on_her_controllers_turn_at_instant_speed_for_seven_life() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let vona = cast_named(&mut game, player, "Vona, Butcher of Magan", None);
    settle(&mut game);
    assert!(
        game.keywords(vona)
            .contains(Keywords::VIGILANCE.union(Keywords::LIFELINK))
    );
    game.state.objects[vona as usize].summoning_sick = false;
    let rival = put(&mut game, opponent, "Glorious Anthem", Zone::Battlefield);
    let land = put(&mut game, opponent, "Forest", Zone::Battlefield);
    let mut poor = game.clone();
    poor.state.players[player.index()].life = 6;
    reject(&mut poor, activation(vona, 0));

    act(&mut game, Action::Pass);
    let shock = cast_named(&mut game, opponent, "Shock", Some(Target::Player(player)));
    act(&mut game, Action::Pass);
    act(&mut game, activation(vona, 0));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    target(&mut game, Target::Card(rival));
    pay_if_due(&mut game);
    assert!(game.object_view(vona).tapped);
    assert_eq!(game.state.players[player.index()].life, 13);
    assert_eq!(game.object_view(shock).zone, Zone::Stack);
    settle(&mut game);
    assert_eq!(game.object_view(rival).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].life, 11);
}

#[test]
fn waker_pays_x_and_keeps_its_animated_lands_old_type_and_mana() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let waker = cast_named(&mut game, player, "Waker of the Wilds", None);
    settle(&mut game);
    let land = put(&mut game, player, "Forest", Zone::Battlefield);
    let enemy = put(&mut game, opponent, "Forest", Zone::Battlefield);
    act(&mut game, activation(waker, 0));
    act(&mut game, Action::ChooseX { value: 3 });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    target(&mut game, Target::Card(land));
    pay(&mut game);
    settle(&mut game);
    let animated = game.object_view(land);
    assert_eq!(animated.kinds & 3, 3);
    assert_eq!((animated.power, animated.toughness), (3, 3));
    assert!(animated.has_subtype("Forest"));
    assert!(animated.has_subtype("Elemental"));
    assert!(animated.keywords.contains(Keywords::HASTE));
    let before = game.state.players[player.index()].mana[4];
    act(&mut game, Action::TapMana { card: land });
    assert_eq!(game.state.players[player.index()].mana[4], before + 1);
    let turn = game.state.turn;
    for _ in 0..32 {
        if game.state.turn != turn {
            break;
        }
        choose(&mut game, |action| {
            matches!(
                action,
                Action::Pass | Action::FinishAttackers | Action::FinishBlockers
            )
        });
    }
    assert_ne!(game.state.turn, turn);
    assert_eq!(stats(&game, land), (3, 3));
}

#[test]
fn avatar_joins_many_pending_toughness_triggers_to_the_exact_departures() {
    let player = Player::P0;
    let opponent = player.other();
    let mut work = Vec::new();
    for width in [16u32, 64] {
        let mut game = scenario(player);
        let avatar = cast_named(&mut game, player, "Verdant Sun's Avatar", None);
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].life, 25);

        let march = put(&mut game, player, "March of the Multitudes", Zone::Hand);
        game.state.players[player.index()].mana = [2, 0, 0, 0, 1, width];
        act(&mut game, Action::AnnounceCast { card: march });
        act(&mut game, Action::ChooseX { value: width });
        pay(&mut game);
        pass_pair(&mut game);
        for _ in 0..width {
            if game.state.pending == Pending::Priority {
                break;
            }
            choose(&mut game, |action| {
                matches!(action, Action::PutTrigger { .. })
            });
        }
        assert_eq!(game.state.stack.len(), width as usize);

        game.state.players[player.index()].mana = [1, 0, 0, 0, 0, 2];
        cast_named(&mut game, player, "Rallying Roar", None);
        pass_pair(&mut game);
        let soldiers: Vec<_> = game
            .observe(player)
            .objects
            .into_iter()
            .filter(|object| {
                object.zone == Zone::Battlefield
                    && object.is_token()
                    && object.has_subtype("Soldier")
            })
            .map(|object| {
                assert_eq!(object.toughness, 2);
                object.id
            })
            .collect();
        assert_eq!(soldiers.len(), width as usize);
        assert_eq!(game.state.stack.len(), width as usize);

        act(&mut game, Action::Pass);
        cast_named(&mut game, opponent, "Fiery Cannonade", None);
        act(&mut game, Action::Pass);
        Game::take_event_departure_join_rows();
        act(&mut game, Action::Pass);
        work.push((width, Game::take_event_departure_join_rows()));
        assert_eq!(game.object_view(avatar).zone, Zone::Battlefield);
        for soldier in soldiers {
            assert_ne!(game.object_view(soldier).zone, Zone::Battlefield);
        }
        assert_eq!(game.state.stack.len(), width as usize);
        assert_eq!(game.state.players[player.index()].life, 25);

        for _ in 0..width {
            pass_pair(&mut game);
        }
        assert!(game.state.stack.is_empty());
        assert_eq!(
            game.state.players[player.index()].life,
            25 + 2 * i128::from(width)
        );
    }

    eprintln!("ordinary departure join rows at widths 16 and 64: {work:?}");
    assert!(
        work.iter()
            .all(|&(width, inspected)| inspected <= 8 * (width as usize + 1) + 16),
        "ordinary departure join rows at widths 16 and 64: {work:?}",
    );
}
