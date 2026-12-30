//! March of the Machine scenarios for collector numbers 126 through 137.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const PLAYER: Player = Player::P0;

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn announce_activation(game: &mut Game, card: CardId, ability: u16) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
}

fn finish_targets(game: &mut Game) {
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

#[test]
fn tenured_oilcaster_mills_each_player_at_attack_and_counts_the_opponents_graveyard() {
    let mut game = scenario(PLAYER);
    let source = put(&mut game, PLAYER, "Tenured Oilcaster", Zone::Battlefield);
    for _ in 0..7 {
        put(&mut game, PLAYER.other(), "Forest", Zone::Graveyard);
    }
    let own_top = put(&mut game, PLAYER, "Island", Zone::Library);
    let enemy_top = put(&mut game, PLAYER.other(), "Mountain", Zone::Library);
    assert_eq!(stats(&game, source), (2, 4));
    assert!(game.keywords(source).contains(Keywords::MENACE));

    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: source });
    act(&mut game, Action::FinishAttackers);
    settle(&mut game);
    assert_eq!(game.object_view(own_top).zone, Zone::Graveyard);
    assert_eq!(game.object_view(enemy_top).zone, Zone::Graveyard);
    assert_eq!(stats(&game, source), (5, 4));
    game.move_object(enemy_top, Zone::Exile);
    assert_eq!(stats(&game, source), (2, 4));
}

#[test]
fn traumatic_revelation_can_discard_a_battle_or_decline_to_incubate() {
    let mut game = scenario(PLAYER);
    let reveal = put(&mut game, PLAYER, "Traumatic Revelation", Zone::Hand);
    let siege = put(
        &mut game,
        PLAYER.other(),
        "@fixture/siege-front",
        Zone::Hand,
    );
    let land = put(&mut game, PLAYER.other(), "Plains", Zone::Hand);
    cast(&mut game, reveal, Some(Target::Player(PLAYER.other())));
    pass_pair(&mut game);
    let object = Some(game.object_ref(land));
    reject(&mut game, Action::ChooseHandCard { object });
    assert!(
        game.observe(PLAYER)
            .known_hand
            .contains(&game.object_ref(land))
    );

    let mut discard = game.clone();
    let object = Some(discard.object_ref(siege));
    act(&mut discard, Action::ChooseHandCard { object });
    settle(&mut discard);
    assert_eq!(discard.object_view(siege).zone, Zone::Graveyard);
    assert!(
        !discard
            .state
            .objects
            .iter()
            .any(|object| object.card == Card::from_catalogue_id(6068))
    );

    act(&mut game, Action::ChooseHandCard { object: None });
    settle(&mut game);
    assert_eq!(game.object_view(siege).zone, Zone::Hand);
    let token = game
        .state
        .objects
        .iter()
        .position(|object| {
            object.card == Card::from_catalogue_id(6068) && object.zone == Zone::Battlefield
        })
        .unwrap() as CardId;
    assert_eq!(game.counter_count(token, CounterKind::PlusOne), 3);
}

#[test]
fn unseal_mills_both_players_before_choosing_two_creatures_from_its_controllers_graveyard() {
    let mut game = scenario(PLAYER);
    let spell = put(&mut game, PLAYER, "Unseal the Necropolis", Zone::Hand);
    let old = put(&mut game, PLAYER, "Hill Giant", Zone::Graveyard);
    let milled = put(&mut game, PLAYER, "Bear Cub", Zone::Library);
    let opponent = put(&mut game, PLAYER.other(), "Bear Cub", Zone::Library);
    cast(&mut game, spell, None);
    pass_pair(&mut game);
    assert_eq!(game.object_view(milled).zone, Zone::Graveyard);
    assert_eq!(game.object_view(opponent).zone, Zone::Graveyard);
    let object = game.object_ref(opponent);
    reject(&mut game, Action::SelectGraveyardReturn { object });
    let mut decline = game.clone();
    act(&mut decline, Action::FinishGraveyardReturn);
    settle(&mut decline);
    assert_eq!(decline.object_view(old).zone, Zone::Graveyard);
    assert_eq!(decline.object_view(milled).zone, Zone::Graveyard);
    for card in [milled, old] {
        let object = game.object_ref(card);
        act(&mut game, Action::SelectGraveyardReturn { object });
    }
    if game
        .legal_actions()
        .contains(&Action::FinishGraveyardReturn)
    {
        act(&mut game, Action::FinishGraveyardReturn);
    }
    settle(&mut game);
    assert_eq!(game.object_view(old).zone, Zone::Hand);
    assert_eq!(game.object_view(milled).zone, Zone::Hand);
}

#[test]
fn vanquish_cannot_destroy_a_creature_whose_power_grows_above_three_in_response() {
    let mut game = scenario(PLAYER);
    let kill = put(&mut game, PLAYER, "Vanquish the Weak", Zone::Hand);
    let small = put(&mut game, PLAYER.other(), "Hill Giant", Zone::Battlefield);
    let big = put(&mut game, PLAYER.other(), "Serra Angel", Zone::Battlefield);
    let trick = put(&mut game, PLAYER.other(), "Coming In Hot", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: kill });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(big),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(small),
        },
    );
    finish_targets(&mut game);
    pay(&mut game);
    let mut unbuffed = game.clone();
    settle(&mut unbuffed);
    assert_eq!(unbuffed.object_view(small).zone, Zone::Graveyard);

    act(&mut game, Action::Pass);
    cast(&mut game, trick, Some(Target::Card(small)));
    pass_pair(&mut game);
    choose(&mut game, |action| {
        matches!(action, Action::ArrangeLibrary { .. })
    });
    settle(&mut game);
    assert_eq!(stats(&game, small), (4, 3));
    assert!(game.keywords(small).contains(Keywords::FIRST_STRIKE));
}

#[test]
fn scrapchomper_pays_a_land_or_artifact_and_draws_on_resolution() {
    for name in ["Forest", "Short Bow"] {
        let mut game = scenario(PLAYER);
        let source = put(&mut game, PLAYER, "Akki Scrapchomper", Zone::Battlefield);
        let cost = put(&mut game, PLAYER, name, Zone::Battlefield);
        let illegal = put(&mut game, PLAYER, "Bear Cub", Zone::Battlefield);
        let draw = put(&mut game, PLAYER, "Island", Zone::Library);
        announce_activation(&mut game, source, 0);
        let object = game.object_ref(illegal);
        reject(&mut game, Action::ChooseAdditionalCost { object });
        let object = game.object_ref(cost);
        act(&mut game, Action::ChooseAdditionalCost { object });
        pay(&mut game);
        assert_eq!(game.object_view(cost).zone, Zone::Graveyard);
        assert!(game.object_view(source).tapped);
        assert_eq!(game.object_view(draw).zone, Zone::Library);
        settle(&mut game);
        assert_eq!(game.object_view(draw).zone, Zone::Hand);
    }
}

#[test]
fn beamtown_beatstick_gives_menace_and_creates_treasure_for_attacking_a_battle() {
    let mut game = scenario(PLAYER);
    let equipment = put(&mut game, PLAYER, "Beamtown Beatstick", Zone::Hand);
    let creature = put(&mut game, PLAYER, "Bear Cub", Zone::Battlefield);
    let battle = put(&mut game, PLAYER, "@fixture/siege-front", Zone::Battlefield);
    game.add_counter(battle, CounterKind::Defense, 7);
    let defender = game.object_ref(battle);
    game.set_battle_protector(defender, PLAYER.other());
    cast(&mut game, equipment, None);
    settle(&mut game);
    announce_activation(&mut game, equipment, 0);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(creature),
        },
    );
    finish_targets(&mut game);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, creature), (3, 2));
    assert!(game.keywords(creature).contains(Keywords::MENACE));

    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(
        &mut game,
        Action::AttackBattle {
            card: creature,
            defender,
        },
    );
    act(&mut game, Action::FinishAttackers);
    pass_pair(&mut game);
    act(&mut game, Action::FinishBlockers);
    pass_pair(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(battle, CounterKind::Defense), 4);
    assert!(
        game.state
            .objects
            .iter()
            .any(|object| object.card == Card::from_catalogue_id(5302)
                && object.zone == Zone::Battlefield
                && object.controller == PLAYER)
    );
}

#[test]
fn bloodfeather_only_returns_on_a_qualified_spell_damage_event_and_for_red_mana() {
    let mut game = scenario(PLAYER);
    let phoenix = put(&mut game, PLAYER, "Bloodfeather Phoenix", Zone::Graveyard);
    let first = put(&mut game, PLAYER, "Shock", Zone::Hand);
    let second = put(&mut game, PLAYER, "Shock", Zone::Hand);
    cast(&mut game, first, Some(Target::Player(PLAYER)));
    settle(&mut game);
    assert_eq!(game.object_view(phoenix).zone, Zone::Graveyard);

    cast(&mut game, second, Some(Target::Player(PLAYER.other())));
    pass_pair(&mut game);
    pass_pair(&mut game);
    let request = game.observe(PLAYER).resolution_payment.unwrap();
    assert_eq!(request.payer, PLAYER);
    assert_eq!(request.cost.colored, [0, 0, 0, 1, 0, 0]);
    assert!(request.costs.is_empty());
    assert_eq!(request.selected_cost, None);
    let mut decline = game.clone();
    act(&mut decline, Action::DeclineResolutionMana);
    settle(&mut decline);
    assert_eq!(decline.object_view(phoenix).zone, Zone::Graveyard);
    act(
        &mut game,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 1, 0, 0],
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(phoenix).zone, Zone::Battlefield);
    assert!(
        game.keywords(phoenix).contains(
            Keywords::FLYING
                .union(Keywords::CANT_BLOCK)
                .union(Keywords::HASTE)
        )
    );
}

#[test]
fn convoked_burning_suns_fury_boosts_both_targets_and_city_triples_friendly_damage() {
    let mut game = scenario(PLAYER);
    let creature = put(&mut game, PLAYER, "Hill Giant", Zone::Battlefield);
    let second = put(&mut game, PLAYER.other(), "Bear Cub", Zone::Battlefield);
    let fury = put(&mut game, PLAYER, "Burning Sun's Fury", Zone::Hand);
    let city = put(&mut game, PLAYER, "City on Fire", Zone::Hand);
    let shock = put(&mut game, PLAYER, "Shock", Zone::Hand);
    game.state.players[PLAYER.index()].mana = [0, 0, 0, 0, 0, 1];
    act(&mut game, Action::AnnounceCast { card: fury });
    for id in [creature, second] {
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    finish_targets(&mut game);
    act(&mut game, Action::BeginConvoke);
    let object = game.object_ref(creature);
    act(
        &mut game,
        Action::ChooseConvoker {
            object,
            contribution: ConvokeContribution::Red,
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, creature), (5, 3));
    assert_eq!(stats(&game, second), (4, 2));
    assert!(game.keywords(creature).contains(Keywords::HASTE));
    assert!(game.keywords(second).contains(Keywords::HASTE));

    game.state.players[PLAYER.index()].mana = [0, 0, 0, 4, 0, 5];
    cast(&mut game, city, None);
    settle(&mut game);
    cast(&mut game, shock, Some(Target::Player(PLAYER.other())));
    settle(&mut game);
    assert_eq!(game.state.players[PLAYER.other().index()].life, 14);
}

#[test]
fn chandra_copies_once_and_can_spend_variable_loyalty_to_damage_two_targets() {
    let mut game = scenario(PLAYER);
    let walker = put(&mut game, PLAYER, "Chandra, Hope's Beacon", Zone::Hand);
    let first = put(&mut game, PLAYER, "Shock", Zone::Hand);
    let second = put(&mut game, PLAYER, "Shock", Zone::Hand);
    let bear = put(&mut game, PLAYER.other(), "Bear Cub", Zone::Battlefield);
    let target = Target::Player(PLAYER.other());
    cast(&mut game, walker, None);
    settle(&mut game);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 5);

    cast(&mut game, first, Some(target));
    pass_pair(&mut game);
    if game.legal_actions().contains(&Action::FinishStackTargets) {
        act(&mut game, Action::FinishStackTargets);
    }
    settle(&mut game);
    assert_eq!(game.state.players[PLAYER.other().index()].life, 16);
    cast(&mut game, second, Some(target));
    settle(&mut game);
    assert_eq!(game.state.players[PLAYER.other().index()].life, 14);

    announce_activation(&mut game, walker, 2);
    act(&mut game, Action::ChooseSourceCounterAmount { amount: 2 });
    for target in [Target::Card(bear), target] {
        act(&mut game, Action::ChooseTarget { target });
    }
    finish_targets(&mut game);
    pay(&mut game);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 3);
    settle(&mut game);
    assert_eq!(game.object_view(bear).zone, Zone::Graveyard);
    assert_eq!(game.state.players[PLAYER.other().index()].life, 12);
}

#[test]
fn chandra_can_split_two_colored_mana_or_allow_one_qualified_spell_from_five_exiles() {
    let mut game = scenario(PLAYER);
    let walker = put(&mut game, PLAYER, "Chandra, Hope's Beacon", Zone::Hand);
    let land = put(&mut game, PLAYER, "Island", Zone::Library);
    let first = put(&mut game, PLAYER, "Shock", Zone::Library);
    let second = put(&mut game, PLAYER, "Opt", Zone::Library);
    cast(&mut game, walker, None);
    settle(&mut game);

    let mut mana = game.clone();
    mana.state.players[PLAYER.index()].mana = [0; 6];
    announce_activation(&mut mana, walker, 0);
    if matches!(mana.state.pending, Pending::PayCosts { .. }) {
        pay(&mut mana);
    }
    assert_eq!(mana.counter_count(walker, CounterKind::Loyalty), 7);
    pass_pair(&mut mana);
    let production = [1, 0, 0, 1, 0, 0];
    act(&mut mana, Action::ChooseMana { production });
    settle(&mut mana);
    assert_eq!(mana.state.players[PLAYER.index()].mana, production);

    announce_activation(&mut game, walker, 1);
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 6);
    game.move_object(walker, Zone::Graveyard);
    settle(&mut game);
    let view = game.observe(PLAYER);
    let [allowance] = view.paid_exile_allowances.as_slice() else {
        panic!("expected one allowance from Chandra's ability");
    };
    assert_eq!(allowance.objects.len(), 5);
    let announce = |game: &Game, card| Action::AnnounceExileAllowance {
        object: game.object_ref(card),
        allowance: allowance.id,
        face: CastFace::Normal,
        flash_surcharge: false,
    };
    let illegal = announce(&game, land);
    reject(&mut game, illegal);
    let first = announce(&game, first);
    act(&mut game, first);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(PLAYER.other()),
        },
    );
    finish_targets(&mut game);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[PLAYER.other().index()].life, 18);
    let second = announce(&game, second);
    reject(&mut game, second);
}

#[test]
fn etali_casts_from_both_exile_groups_and_the_same_transformed_creature_delivers_poison() {
    let mut game = scenario(PLAYER);
    let etali = put(&mut game, PLAYER, "Etali, Primal Conqueror", Zone::Hand);
    let our_spell = put(&mut game, PLAYER, "Bear Cub", Zone::Library);
    let our_land = put(&mut game, PLAYER, "Forest", Zone::Library);
    let other_spell = put(&mut game, PLAYER.other(), "Hill Giant", Zone::Library);
    let other_land = put(&mut game, PLAYER.other(), "Mountain", Zone::Library);
    cast(&mut game, etali, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    for card in [our_land, other_land] {
        assert_eq!(game.object_view(card).zone, Zone::Exile);
        let object = game.object_ref(card);
        reject(
            &mut game,
            Action::CastExiledDuringResolution {
                object,
                face: CastFace::Normal,
            },
        );
    }
    for card in [our_spell, other_spell] {
        let object = game.object_ref(card);
        act(
            &mut game,
            Action::CastExiledDuringResolution {
                object,
                face: CastFace::Normal,
            },
        );
        pay(&mut game);
    }
    if game
        .legal_actions()
        .contains(&Action::FinishResolutionCasts)
    {
        act(&mut game, Action::FinishResolutionCasts);
    }
    settle(&mut game);
    assert_eq!(game.object_view(our_spell).controller, PLAYER);
    assert_eq!(game.object_view(other_spell).controller, PLAYER);
    assert_eq!(game.object_view(other_spell).owner, PLAYER.other());
    assert!(
        game.object_view(our_spell).is_creature() && game.object_view(other_spell).is_creature()
    );
    assert_eq!(stats(&game, etali), (7, 7));

    let exact = game.object_ref(etali);
    game.state.players[PLAYER.index()].mana = [0, 0, 0, 0, 1, 9];
    announce_activation(&mut game, etali, 0);
    let life_route = game
        .observe(PLAYER)
        .cost_choices
        .into_iter()
        .find(|choice| choice.activation_route == Some(ActivationCostRoute::PhyrexianLife))
        .unwrap();
    act(
        &mut game,
        Action::ChooseActivationCost {
            cost: life_route.index,
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_ref(etali), exact);
    assert_eq!(game.state.players[PLAYER.index()].life, 18);
    assert_eq!(stats(&game, etali), (11, 11));
    assert!(
        game.keywords(etali)
            .contains(Keywords::TRAMPLE.union(Keywords::INDESTRUCTIBLE))
    );

    game.state.objects[etali as usize].summoning_sick = false;
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: etali });
    act(&mut game, Action::FinishAttackers);
    pass_pair(&mut game);
    act(&mut game, Action::FinishBlockers);
    pass_pair(&mut game);
    assert_eq!(game.state.players[PLAYER.other().index()].life, 9);
    assert!(game.outcome().is_none());
    settle(&mut game);
    assert_eq!(
        game.state.players[PLAYER.other().index()].player_counter(PlayerCounterKind::Poison),
        11
    );
    assert!(game.outcome().is_some());
}
