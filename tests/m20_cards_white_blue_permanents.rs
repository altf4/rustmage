//! M20 declaration, granted activation, token, and loyalty wiring.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn target(game: &mut Game, id: CardId) {
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(id),
        },
    );
}

fn pay_if_needed(game: &mut Game) {
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn activate(game: &mut Game, card: CardId, ability: u16, targets: &[CardId]) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
    for &id in targets {
        target(game, id);
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    pay_if_needed(game);
}

fn attached(game: &mut Game, aura: CardId) {
    let grantor = game.object_ref(aura);
    act(
        game,
        Action::AnnounceAttachedAbility {
            grantor,
            ability: 0,
        },
    );
    pay_if_needed(game);
}

fn declaration(game: &mut Game) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
}

fn token(game: &Game, recipe: u16) -> CardId {
    game.state
        .objects
        .iter()
        .position(|object| {
            object.card == Card::from_catalogue_id(recipe) && object.zone == Zone::Battlefield
        })
        .unwrap() as CardId
}

#[test]
fn guardian_protects_the_declaration_and_pegasus_needs_company() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let angel = put(&mut game, player, "Angelic Guardian", Zone::Battlefield);
    let pegasus = put(&mut game, player, "Loyal Pegasus", Zone::Battlefield);
    let companion = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    assert!(game.keywords(angel).contains(Keywords::FLYING));
    assert!(game.keywords(pegasus).contains(Keywords::FLYING));
    declaration(&mut game);

    let mut alone = game.clone();
    alone.state.objects[angel as usize].tapped = true;
    alone.state.objects[companion as usize].tapped = true;
    reject(&mut alone, Action::Attack { card: pegasus });

    act(&mut game, Action::Attack { card: pegasus });
    reject(&mut game, Action::FinishAttackers);
    act(&mut game, Action::Attack { card: companion });
    act(&mut game, Action::FinishAttackers);
    let trigger = game.state.stack.last().unwrap();
    assert_eq!(trigger.source.unwrap().id, angel);
    assert!(trigger.targets.is_empty());

    let mut reentered = game.clone();
    reentered.move_object(companion, Zone::Exile);
    reentered.move_object(companion, Zone::Battlefield);
    settle(&mut reentered);
    assert!(
        reentered
            .keywords(pegasus)
            .contains(Keywords::INDESTRUCTIBLE)
    );
    assert!(
        !reentered
            .keywords(companion)
            .contains(Keywords::INDESTRUCTIBLE)
    );

    settle(&mut game);
    assert!(!game.keywords(angel).contains(Keywords::INDESTRUCTIBLE));
    for id in [pegasus, companion] {
        assert!(game.keywords(id).contains(Keywords::INDESTRUCTIBLE));
    }

    let mut blocking = scenario(opponent);
    let attacker = put(&mut blocking, opponent, "Hill Giant", Zone::Battlefield);
    let pegasus = put(&mut blocking, player, "Loyal Pegasus", Zone::Battlefield);
    let cub = put(&mut blocking, player, "Bear Cub", Zone::Battlefield);
    declaration(&mut blocking);
    act(&mut blocking, Action::Attack { card: attacker });
    act(&mut blocking, Action::FinishAttackers);
    pass_pair(&mut blocking);
    act(
        &mut blocking,
        Action::Block {
            blocker: pegasus,
            attacker,
        },
    );
    reject(&mut blocking, Action::FinishBlockers);
    act(
        &mut blocking,
        Action::Block {
            blocker: cub,
            attacker,
        },
    );
    act(&mut blocking, Action::FinishBlockers);
}

#[test]
fn gauntlets_uses_toughness_in_combat_and_grants_the_bearer_untap() {
    let player = Player::P1;
    let mut game = scenario(player);
    let giant = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let gauntlets = put(&mut game, player, "Gauntlets of Light", Zone::Hand);
    cast(&mut game, gauntlets, Some(Target::Card(giant)));
    settle(&mut game);
    assert_eq!(stats(&game, giant), (3, 5));
    game.state.objects[giant as usize].tapped = true;
    attached(&mut game, gauntlets);
    settle(&mut game);
    assert!(!game.object_view(giant).tapped);
    declaration(&mut game);
    act(&mut game, Action::Attack { card: giant });
    act(&mut game, Action::FinishAttackers);
    pass_pair(&mut game);
    act(&mut game, Action::FinishBlockers);
    for _ in 0..6 {
        if game.state.players[player.other().index()].life == 15 {
            break;
        }
        act(&mut game, Action::Pass);
    }
    assert_eq!(game.state.players[player.other().index()].life, 15);
}

#[test]
fn hard_cover_grants_the_enchanted_creatures_controller_a_tap_loot() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let creature = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let cover = put(&mut game, player, "Hard Cover", Zone::Hand);
    let discard = put(&mut game, opponent, "Island", Zone::Hand);
    cast(&mut game, cover, Some(Target::Card(creature)));
    settle(&mut game);
    assert_eq!(stats(&game, creature), (2, 4));
    let grantor = game.object_ref(cover);
    reject(
        &mut game,
        Action::AnnounceAttachedAbility {
            grantor,
            ability: 0,
        },
    );
    act(&mut game, Action::Pass);
    attached(&mut game, cover);
    assert!(game.object_view(creature).tapped);
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(opponent));
    act(&mut game, Action::Discard { card: discard });
    settle(&mut game);
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
    assert_eq!(game.hand_count(opponent), 1);
    assert_eq!(game.hand_count(player), 0);
}

#[test]
fn executioner_makes_a_flying_spirit_and_herald_targets_other_flyers() {
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let spirit_maker = put(&mut game, player, "Hanged Executioner", Zone::Hand);
    let herald = put(&mut game, player, "Herald of the Sun", Zone::Battlefield);
    let grounded = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut game, opponent, "Healer's Hawk", Zone::Battlefield);
    cast(&mut game, spirit_maker, None);
    settle(&mut game);
    let spirit = token(&game, 5342);
    assert!(game.keywords(spirit_maker).contains(Keywords::FLYING));
    assert!(game.keywords(herald).contains(Keywords::FLYING));
    assert!(game.keywords(spirit).contains(Keywords::FLYING));
    assert_eq!(stats(&game, spirit), (1, 1));

    act(
        &mut game,
        Action::AnnounceActivate {
            card: herald,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    for illegal in [herald, grounded] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(illegal),
            },
        );
    }
    let mut enemy = game.clone();
    target(&mut enemy, foe);
    pay(&mut enemy);
    settle(&mut enemy);
    assert_eq!(enemy.counter_count(foe, CounterKind::PlusOne), 1);

    target(&mut game, spirit);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(spirit, CounterKind::PlusOne), 1);
    activate(&mut game, spirit_maker, 0, &[grounded]);
    assert_eq!(game.object_view(spirit_maker).zone, Zone::Exile);
    settle(&mut game);
    assert_eq!(game.object_view(grounded).zone, Zone::Exile);
}

#[test]
fn master_splicer_creates_a_phyrexian_golem_and_boosts_only_its_controllers_golems() {
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Master Splicer", Zone::Hand);
    let golem_recipe = Card::from_catalogue_id(5273);
    let other_own = game.state.objects.len() as CardId;
    game.create_tokens(player, golem_recipe, 1, false);
    let opposing = game.state.objects.len() as CardId;
    game.create_tokens(player.other(), golem_recipe, 1, false);
    cast(&mut game, source, None);
    settle(&mut game);
    let golem = token(&game, 6682);
    let view = game.object_view(golem);
    assert!(view.has_subtype("Golem") && view.has_subtype("Phyrexian"));
    assert_eq!(stats(&game, golem), (4, 4));
    assert_eq!(stats(&game, other_own), (4, 4));
    assert_eq!(stats(&game, opposing), (3, 3));
    game.move_object(source, Zone::Graveyard);
    assert_eq!(stats(&game, golem), (3, 3));
    assert_eq!(stats(&game, other_own), (3, 3));
}

#[test]
fn inspiring_leader_loyalty_choices_apply_the_counter_exile_and_combat_effects() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let leader = put(&mut game, player, "Ajani, Inspiring Leader", Zone::Hand);
    let own = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    cast(&mut game, leader, None);
    settle(&mut game);
    assert_eq!(game.counter_count(leader, CounterKind::Loyalty), 5);

    let mut plus = game.clone();
    activate(&mut plus, leader, 0, &[own]);
    settle(&mut plus);
    assert_eq!(plus.state.players[player.index()].life, 22);
    assert_eq!(plus.counter_count(own, CounterKind::PlusOne), 2);
    let mut no_target = game.clone();
    activate(&mut no_target, leader, 0, &[]);
    settle(&mut no_target);
    assert_eq!(no_target.state.players[player.index()].life, 22);

    let mut exile = game.clone();
    activate(&mut exile, leader, 1, &[enemy]);
    settle(&mut exile);
    assert_eq!(exile.object_view(enemy).zone, Zone::Exile);
    assert_eq!(exile.state.players[opponent.index()].life, 22);

    game.add_counter(leader, CounterKind::Loyalty, 5);
    activate(&mut game, leader, 2, &[]);
    settle(&mut game);
    assert!(
        game.keywords(own)
            .contains(Keywords::FLYING.union(Keywords::DOUBLE_STRIKE))
    );
    assert_eq!(game.keywords(enemy), Keywords::NONE);
    assert_eq!(game.object_view(leader).zone, Zone::Graveyard);
}

#[test]
fn pride_uses_one_scaled_life_event_and_the_starting_life_threshold() {
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let pride = put(
        &mut game,
        player,
        "Ajani, Strength of the Pride",
        Zone::Hand,
    );
    let creature = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let opposing_creature = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let opposing_artifact = put(&mut game, opponent, "Short Bow", Zone::Battlefield);
    let own_artifact = put(&mut game, player, "Short Bow", Zone::Battlefield);
    let land = put(&mut game, opponent, "Forest", Zone::Battlefield);
    cast(&mut game, pride, None);
    settle(&mut game);

    let mut plus = game.clone();
    activate(&mut plus, pride, 0, &[]);
    settle(&mut plus);
    assert_eq!(plus.state.players[player.index()].life, 22);
    assert_eq!(
        plus.state.players[player.index()].life_gain_events_this_turn,
        1
    );

    let mut token_mode = game.clone();
    activate(&mut token_mode, pride, 1, &[]);
    settle(&mut token_mode);
    let pridemate = token(&token_mode, 5462);
    assert_eq!(stats(&token_mode, pridemate), (2, 2));
    let gain = put(&mut token_mode, player, "Dawning Angel", Zone::Hand);
    cast(&mut token_mode, gain, None);
    settle(&mut token_mode);
    assert_eq!(token_mode.counter_count(pridemate, CounterKind::PlusOne), 1);

    for life in [34, 35] {
        let mut branch = game.clone();
        branch.state.players[player.index()].life = life;
        activate(&mut branch, pride, 2, &[]);
        settle(&mut branch);
        let expected = if life == 35 {
            Zone::Exile
        } else {
            Zone::Battlefield
        };
        for id in [pride, opposing_creature, opposing_artifact] {
            assert_eq!(branch.object_view(id).zone, expected);
        }
        for id in [creature, own_artifact, land] {
            assert!(branch.on_battlefield(id));
        }
    }
}

#[test]
fn celestial_wind_modes_use_live_flyers_and_messenger_needs_a_yanling_planeswalker() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let mu = put(&mut game, player, "Mu Yanling, Celestial Wind", Zone::Hand);
    let messenger = put(&mut game, player, "Celestial Messenger", Zone::Hand);
    let own = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let flyer = put(&mut game, opponent, "Serra Angel", Zone::Battlefield);
    cast(&mut game, mu, None);
    settle(&mut game);
    assert_eq!(game.counter_count(mu, CounterKind::Loyalty), 5);

    let mut weaker = game.clone();
    activate(&mut weaker, mu, 0, &[flyer]);
    settle(&mut weaker);
    assert_eq!(stats(&weaker, flyer), (-1, 4));
    assert!(weaker.keywords(flyer).contains(Keywords::FLYING));

    let mut bounce = game.clone();
    activate(&mut bounce, mu, 1, &[own, flyer]);
    settle(&mut bounce);
    assert_eq!(bounce.object_view(own).zone, Zone::Hand);
    assert_eq!(bounce.object_view(flyer).zone, Zone::Hand);

    game.state.step = Step::Upkeep;
    game.state.active = opponent;
    cast(&mut game, messenger, None);
    settle(&mut game);
    assert_eq!(stats(&game, messenger), (4, 3));
    assert!(game.keywords(messenger).contains(Keywords::FLYING));
    game.state.active = player;
    game.state.priority = player;
    game.state.step = Step::Main1;
    game.add_counter(mu, CounterKind::Loyalty, 3);
    activate(&mut game, mu, 2, &[]);
    settle(&mut game);
    assert_eq!(stats(&game, messenger), (9, 8));
    assert_eq!(stats(&game, flyer), (4, 4));
    assert_eq!(stats(&game, own), (2, 2));
    game.move_object(mu, Zone::Exile);
    assert_eq!(stats(&game, messenger), (8, 7));
}
