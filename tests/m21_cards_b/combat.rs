use crate::flows::{
    advance, apply_raw_and_index, attack, choose_targets, resolve, start_step, tokens,
};
use crate::support::*;
use crate::{cast_named, next_turn};
use rustmage_core::{cards::*, engine::*};

#[test]
fn emancipation_triples_its_controllers_player_and_permanent_damage() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    cast_named(&mut game, "Fiery Emancipation", None);
    resolve(&mut game);
    let giant = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    cast_named(&mut game, "Shock", Some(Target::Card(giant)));
    resolve(&mut game);
    assert_eq!(game.object_view(giant).zone, Zone::Graveyard);
    cast_named(&mut game, "Shock", Some(Target::Player(opponent)));
    resolve(&mut game);
    assert_eq!(game.state.players[opponent.index()].life, STARTING_LIFE - 6);
    act(&mut game, Action::Pass);
    cast_named(&mut game, "Shock", Some(Target::Player(player)));
    resolve(&mut game);
    assert_eq!(game.state.players[player.index()].life, STARTING_LIFE - 2);
}

#[test]
fn furious_rise_checks_four_power_and_replaces_only_its_own_permission() {
    let player = Player::P0;
    let mut game = scenario(player);
    let rise = put(&mut game, player, "Furious Rise", Zone::Battlefield);
    let giant = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let old = put(&mut game, player, "Forest", Zone::Library);
    start_step(&mut game, Step::End);
    assert!(game.state.stack.is_empty());
    game.add_counter(giant, CounterKind::PlusOne, 1);

    start_step(&mut game, Step::End);
    let mut weak = game.clone();
    weak.remove_all_counters(giant);
    resolve(&mut weak);
    assert_eq!(weak.object_view(old).zone, Zone::Library);
    resolve(&mut game);
    assert_eq!(game.object_view(old).zone, Zone::Exile);
    let allowed = |game: &Game, card| {
        game.observe(player)
            .exile_permissions
            .iter()
            .any(|grant| grant.object == game.object_ref(card))
    };
    assert!(allowed(&game, old));
    let newest = put(&mut game, player, "Island", Zone::Library);
    start_step(&mut game, Step::End);
    resolve(&mut game);
    assert!(!allowed(&game, old));
    assert!(allowed(&game, newest));
    game.move_object(rise, Zone::Graveyard);
    assert!(allowed(&game, newest));
}

#[test]
fn furor_buffs_an_opponents_creature_and_requires_it_to_attack() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let creature = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let aura = cast_named(
        &mut game,
        "Furor of the Bitten",
        Some(Target::Card(creature)),
    );
    resolve(&mut game);
    assert_eq!(stats(&game, creature), (4, 4));
    next_turn(&mut game);
    advance(&mut game, |g| g.state.pending == Pending::Attackers);
    let mut detached = game.clone();
    detached.move_object(aura, Zone::Graveyard);
    assert_eq!(stats(&detached, creature), (2, 2));
    act(&mut detached, Action::FinishAttackers);

    reject(&mut game, Action::FinishAttackers);
    act(&mut game, Action::Attack { card: creature });
    act(&mut game, Action::FinishAttackers);
    assert_eq!(game.state.attackers.len(), 1);
}

#[test]
fn gadrak_allows_attacks_at_four_artifacts_and_counts_only_nontoken_deaths() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let dragon = put(
        &mut game,
        player,
        "Gadrak, the Crown-Scourge",
        Zone::Battlefield,
    );
    assert!(game.object_view(dragon).keywords.contains(Keywords::FLYING));
    for _ in 0..3 {
        put(&mut game, player, "Candy Trail", Zone::Battlefield);
    }
    let mut combat = game.clone();
    advance(&mut combat, |g| g.state.pending == Pending::Attackers);
    reject(&mut combat, Action::Attack { card: dragon });
    put(&mut combat, player, "Candy Trail", Zone::Battlefield);
    act(&mut combat, Action::Attack { card: dragon });

    let nontoken = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    let token = game.state.objects.len() as CardId;
    game.create_tokens(opponent, Card::from_catalogue_id(5318), 1, false);
    assert!(game.object_view(token).is_token());
    for creature in [nontoken, token] {
        cast_named(&mut game, "Shock", Some(Target::Card(creature)));
        resolve(&mut game);
    }
    start_step(&mut game, Step::End);
    resolve(&mut game);
    assert_eq!(
        tokens(&game, player, Card::from_catalogue_id(5302)).len(),
        1
    );
}

#[test]
fn goremand_and_jester_see_a_sacrifice_paid_before_the_spell_resolves() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let jester = put(&mut game, player, "Havoc Jester", Zone::Battlefield);
    let own = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let first = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let spell = put(&mut game, player, "Goremand", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    let invalid = game.object_ref(first);
    reject(&mut game, Action::ChooseAdditionalCost { object: invalid });
    let pay_jester = game.object_ref(jester);
    apply_raw_and_index(
        &mut game,
        Action::ChooseAdditionalCost { object: pay_jester },
    );
    pay(&mut game);
    assert_eq!(game.object_view(jester).zone, Zone::Graveyard);
    assert_eq!(game.object_view(spell).zone, Zone::Stack);

    let target = Action::ChooseTarget {
        target: Target::Player(opponent),
    };
    advance(&mut game, |g| g.legal_actions().contains(&target));
    choose_targets(&mut game, &[Target::Player(opponent)]);
    let chosen = game.object_ref(second);
    let sacrifice = |action: &Action| matches!(action, Action::Sacrifice { object } | Action::ChooseEffectObject { object } if *object == chosen);
    advance(&mut game, |g| g.legal_actions().iter().any(sacrifice));
    assert_eq!(game.actor(), Some(opponent));
    assert_eq!(game.state.players[opponent.index()].life, STARTING_LIFE - 1);
    choose(&mut game, sacrifice);
    if game.legal_actions().contains(&Action::FinishEffectChoice) {
        act(&mut game, Action::FinishEffectChoice);
    }
    resolve(&mut game);
    assert_eq!(game.object_view(first).zone, Zone::Battlefield);
    assert_eq!(game.object_view(second).zone, Zone::Graveyard);
    assert_eq!(game.object_view(own).zone, Zone::Battlefield);
    assert!(
        game.object_view(spell)
            .keywords
            .contains(Keywords::FLYING.union(Keywords::TRAMPLE))
    );
}

#[test]
fn blightfang_triggers_once_per_deathtouch_attacker_and_on_noncombat_walker_damage() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let snake = put(&mut game, player, "Hooded Blightfang", Zone::Battlefield);
    let vampire = put(&mut game, player, "Vampire Nighthawk", Zone::Battlefield);
    let walker = put(
        &mut game,
        opponent,
        "The Eternal Wanderer",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 4);
    let hunger = put(&mut game, player, "Cosmic Hunger", Zone::Hand);
    announce(
        &mut game,
        hunger,
        &[Target::Card(snake), Target::Card(walker)],
    );
    resolve(&mut game);
    assert_eq!(game.object_view(walker).zone, Zone::Graveyard);

    advance(&mut game, |g| g.state.pending == Pending::Attackers);
    for attacker in [snake, vampire] {
        act(&mut game, Action::Attack { card: attacker });
    }
    act(&mut game, Action::FinishAttackers);
    resolve(&mut game);
    assert_eq!(game.state.players[opponent.index()].life, STARTING_LIFE - 2);
    assert_eq!(game.state.players[player.index()].life, STARTING_LIFE + 2);
}

#[test]
fn feline_sovereign_protects_other_cats_and_uses_one_damaged_players_target() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let sovereign = put(&mut game, player, "Feline Sovereign", Zone::Battlefield);
    let lion = put(&mut game, player, "Savannah Lions", Zone::Battlefield);
    let dog = put(&mut game, opponent, "Igneous Cur", Zone::Battlefield);
    let own = put(&mut game, player, "Candy Trail", Zone::Battlefield);
    let first = put(&mut game, opponent, "Candy Trail", Zone::Battlefield);
    let second = put(&mut game, opponent, "Candy Trail", Zone::Battlefield);
    assert_eq!(stats(&game, lion), (3, 2));
    assert_eq!(stats(&game, sovereign), (2, 3));
    advance(&mut game, |g| g.state.pending == Pending::Attackers);
    act(&mut game, Action::Attack { card: lion });
    act(&mut game, Action::Attack { card: sovereign });
    act(&mut game, Action::FinishAttackers);
    advance(&mut game, |g| g.state.pending == Pending::Blockers);
    reject(
        &mut game,
        Action::Block {
            blocker: dog,
            attacker: lion,
        },
    );
    assert!(game.legal_actions().contains(&Action::Block {
        blocker: dog,
        attacker: sovereign
    }));
    act(&mut game, Action::FinishBlockers);
    let target = Action::ChooseTarget {
        target: Target::Card(first),
    };
    advance(&mut game, |g| g.legal_actions().contains(&target));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(own),
        },
    );
    choose_targets(&mut game, &[Target::Card(first)]);
    resolve(&mut game);
    assert_eq!(game.object_view(first).zone, Zone::Graveyard);
    assert_eq!(game.object_view(second).zone, Zone::Battlefield);
    assert_eq!(game.state.players[opponent.index()].life, STARTING_LIFE - 5);
}

#[test]
fn historian_rechecks_a_controlled_teferi_at_resolution() {
    let player = Player::P0;
    let mut game = scenario(player);
    let historian = put(&mut game, player, "Historian of Zhalfir", Zone::Battlefield);
    let walker = put(
        &mut game,
        player,
        "Teferi, Temporal Pilgrim",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 4);
    attack(&mut game, historian);
    let mut absent = game.clone();
    absent.move_object(walker, Zone::Graveyard);
    resolve(&mut absent);
    assert_eq!(
        absent.state.players[player.index()].cards_drawn_this_turn,
        0
    );
    resolve(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
}

#[test]
fn mangara_sees_the_second_spell_and_the_two_exact_declared_threats() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(opponent);
    let diplomat = put(
        &mut game,
        player,
        "Mangara, the Diplomat",
        Zone::Battlefield,
    );
    assert!(
        game.object_view(diplomat)
            .keywords
            .contains(Keywords::LIFELINK)
    );
    for draw_count in [0, 1, 1] {
        cast_named(&mut game, "Shock", Some(Target::Player(player)));
        resolve(&mut game);
        assert_eq!(
            game.state.players[player.index()].cards_drawn_this_turn,
            draw_count
        );
    }

    let first = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    let walker = put(&mut game, player, "The Eternal Wanderer", Zone::Battlefield);
    game.add_counter(walker, CounterKind::Loyalty, 4);
    let walker_ref = game.object_ref(walker);
    advance(&mut game, |g| g.state.pending == Pending::Attackers);
    act(&mut game, Action::Attack { card: first });
    act(
        &mut game,
        Action::AttackPlaneswalker {
            card: second,
            defender: walker_ref,
        },
    );
    act(&mut game, Action::FinishAttackers);
    game.move_object(second, Zone::Graveyard);
    resolve(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 2);
}

#[test]
fn mangara_rechecks_the_same_planeswalker_after_its_attacker_dies() {
    let attacker = Player::P0;
    let defender = attacker.other();
    let mut game = scenario(defender);
    put(
        &mut game,
        defender,
        "Mangara, the Diplomat",
        Zone::Battlefield,
    );
    let first = put(&mut game, attacker, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, attacker, "Grizzly Bears", Zone::Battlefield);
    let walker = put(&mut game, attacker, "Basri Ket", Zone::Battlefield);
    game.add_counter(walker, CounterKind::Loyalty, 4);
    let walker_ref = game.object_ref(walker);
    let control = cast_named(&mut game, "Confiscate", Some(Target::Card(walker)));
    resolve(&mut game);
    assert_eq!(game.object_view(walker).controller, defender);
    assert_eq!(game.object_view(control).attached_to, Some(walker_ref));

    next_turn(&mut game);
    advance(&mut game, |g| g.state.pending == Pending::Attackers);
    apply_raw_and_index(&mut game, Action::Attack { card: first });
    apply_raw_and_index(
        &mut game,
        Action::AttackPlaneswalker {
            card: second,
            defender: walker_ref,
        },
    );
    apply_raw_and_index(&mut game, Action::FinishAttackers);
    assert_eq!(game.state.stack.len(), 1);

    game.state.players[attacker.index()].mana[3] = 1;
    cast_named(&mut game, "Shock", Some(Target::Card(second)));
    apply_raw_and_index(&mut game, Action::Pass);
    apply_raw_and_index(&mut game, Action::Pass);
    assert_eq!(game.object_view(second).zone, Zone::Graveyard);
    assert_eq!(game.state.attackers.len(), 1);
    assert_eq!(game.state.stack.len(), 1);
    let after_shock = game.snapshot();

    let mut still_controlled = game.clone();
    resolve(&mut still_controlled);
    assert_eq!(
        still_controlled.state.players[defender.index()].cards_drawn_this_turn,
        1
    );

    let mut reentered = game.clone();
    reentered.move_object(walker, Zone::Exile);
    reentered.move_object(walker, Zone::Battlefield);
    reentered.add_counter(walker, CounterKind::Loyalty, 4);
    assert_ne!(reentered.object_ref(walker), walker_ref);
    assert_eq!(reentered.object_view(walker).controller, attacker);
    resolve(&mut reentered);
    assert_eq!(
        reentered.state.players[defender.index()].cards_drawn_this_turn,
        1
    );

    apply_raw_and_index(&mut game, Action::Pass);
    game.state.players[defender.index()].mana[0] = 2;
    cast_named(&mut game, "Disenchant", Some(Target::Card(control)));
    apply_raw_and_index(&mut game, Action::Pass);
    apply_raw_and_index(&mut game, Action::Pass);
    assert_eq!(game.object_view(control).zone, Zone::Graveyard);
    assert_eq!(game.object_ref(walker), walker_ref);
    assert_eq!(game.object_view(walker).controller, attacker);
    assert_eq!(game.state.stack.len(), 1);
    let mut later_departed = game.clone();
    later_departed.move_object(walker, Zone::Exile);
    resolve(&mut later_departed);
    assert_eq!(
        later_departed.state.players[defender.index()].cards_drawn_this_turn,
        0
    );
    resolve(&mut game);
    assert_eq!(
        game.state.players[defender.index()].cards_drawn_this_turn,
        0
    );

    game.restore(&after_shock).unwrap();
    resolve(&mut game);
    assert_eq!(game.snapshot(), still_controlled.snapshot());
}
