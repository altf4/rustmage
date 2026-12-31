//! Actual Magic Origins black and red definitions and rules outcomes.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn pass(game: &mut Game) {
    act(game, Action::Pass);
}

fn order_trigger(game: &mut Game) {
    choose(game, |action| matches!(action, Action::PutTrigger { .. }));
}

fn until(game: &mut Game, reached: impl Fn(&Game) -> bool) {
    for _ in 0..80 {
        if reached(game) {
            return;
        }
        match &game.state.pending {
            Pending::Priority => pass(game),
            Pending::Blockers => act(game, Action::FinishBlockers),
            Pending::OrderTriggers { .. } => order_trigger(game),
            other => panic!("unexpected Origins scenario choice {other:?}"),
        }
    }
    panic!("Origins scenario did not reach its expected action");
}

fn declare(game: &mut Game, card: CardId) {
    until(game, |game| game.state.pending == Pending::Attackers);
    act(game, Action::Attack { card });
    act(game, Action::FinishAttackers);
    until(game, |game| game.state.pending == Pending::Blockers);
}

fn fund(game: &mut Game, player: Player) {
    game.state.players[player.index()].mana = [8; 6];
}

fn life(game: &Game, player: Player) -> i128 {
    game.state.players[player.index()].life
}

#[test]
fn red_renown_uses_player_combat_and_each_card_keeps_its_additional_ability() {
    let player = Player::P0;
    let opponent = player.other();
    for (name, power, keyword) in [
        ("Acolyte of the Inferno", 3, Keywords::NONE),
        ("Akroan Sergeant", 2, Keywords::FIRST_STRIKE),
        ("Goblin Glory Chaser", 1, Keywords::NONE),
        ("Scab-Clan Berserker", 2, Keywords::HASTE),
    ] {
        let mut game = scenario(player);
        let source = put(&mut game, player, name, Zone::Battlefield);
        assert_eq!(game.object_view(source).power, power);
        assert!(game.keywords(source).contains(keyword));
        assert!(!game.object_view(source).renowned);
        assert!(!game.keywords(source).contains(Keywords::MENACE));
        declare(&mut game, source);
        act(&mut game, Action::FinishBlockers);
        until(&mut game, |game| game.object_view(source).renowned);
        assert_eq!(
            game.counter_count(source, CounterKind::PlusOne),
            1,
            "{name}"
        );
        assert_eq!(life(&game, opponent), 20 - power);
        if name == "Akroan Sergeant" {
            assert_eq!(game.state.step, Step::FirstStrikeDamage);
        }
        if name == "Goblin Glory Chaser" {
            game.pay_counters(source, &Counters::of(CounterKind::PlusOne, 1));
            assert!(game.keywords(source).contains(Keywords::MENACE));
            game.move_object(source, Zone::Exile);
            game.move_object(source, Zone::Battlefield);
            assert!(!game.keywords(source).contains(Keywords::MENACE));
        }
    }
}

#[test]
fn acolyte_damages_each_exact_blocker_before_combat_damage() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = put(
        &mut game,
        player,
        "Acolyte of the Inferno",
        Zone::Battlefield,
    );
    let left = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    let right = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    declare(&mut game, source);
    for blocker in [left, right] {
        act(
            &mut game,
            Action::Block {
                attacker: source,
                blocker,
            },
        );
    }
    act(&mut game, Action::FinishBlockers);
    until(&mut game, |game| game.state.pending == Pending::Priority);
    assert_eq!(game.state.stack.len(), 2);
    assert!(game.state.stack.iter().all(|item| item.targets.is_empty()));
    settle(&mut game);
    assert_eq!(game.object_view(left).zone, Zone::Graveyard);
    assert_eq!(game.object_view(right).damage, 2);
    assert!(!game.object_view(source).renowned);
}

#[test]
fn the_renowned_berserker_damages_the_opposing_caster_after_leaving() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = put(&mut game, player, "Scab-Clan Berserker", Zone::Hand);
    cast(&mut game, source, None);
    settle(&mut game);
    declare(&mut game, source);
    act(&mut game, Action::FinishBlockers);
    until(&mut game, |game| game.object_view(source).renowned);
    until(&mut game, |game| {
        game.actor() == Some(opponent) && game.state.pending == Pending::Priority
    });
    fund(&mut game, opponent);
    let murder = put(&mut game, opponent, "Murder", Zone::Hand);
    cast(&mut game, murder, Some(Target::Card(source)));
    assert_eq!(game.state.stack.len(), 2);
    fund(&mut game, opponent);
    let second = put(&mut game, opponent, "Unsummon", Zone::Hand);
    cast(&mut game, second, Some(Target::Card(source)));
    // The second opposing spell triggers too. Once it bounces the source,
    // the first trigger still deals damage from the original permanent.
    settle(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Hand);
    assert_eq!(life(&game, opponent), 14);
}

#[test]
fn ignition_deals_one_batch_from_the_creature_to_other_creatures_and_opponents() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let dealer = put(&mut game, player, "Healer's Hawk", Zone::Battlefield);
    let friendly = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let spell = put(&mut game, player, "Chandra's Ignition", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(dealer)));
    let pump = put(&mut game, player, "Giant Growth", Zone::Hand);
    cast(&mut game, pump, Some(Target::Card(dealer)));
    settle(&mut game);
    assert_eq!(game.object_view(dealer).damage, 0);
    for victim in [friendly, enemy] {
        assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    }
    assert_eq!(life(&game, opponent), 16);
    assert_eq!(life(&game, player), 32);
    assert_eq!(
        game.state.players[player.index()].life_gain_events_this_turn,
        1
    );
}

#[test]
fn kothophed_counts_opposing_ownership_and_also_sees_lands_die() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let kothophed = put(
        &mut game,
        player,
        "Kothophed, Soul Hoarder",
        Zone::Battlefield,
    );
    assert!(game.keywords(kothophed).contains(Keywords::FLYING));
    let stolen = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let donated = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let land = put(&mut game, opponent, "Forest", Zone::Battlefield);
    game.record_control(game.object_ref(stolen), player, None);
    game.record_control(game.object_ref(donated), opponent, None);
    for (name, target, expected) in [
        ("Murder", donated, 20),
        ("Murder", stolen, 19),
        ("Demolish", land, 18),
    ] {
        fund(&mut game, player);
        let before = game.hand_count(player);
        let removal = put(&mut game, player, name, Zone::Hand);
        cast(&mut game, removal, Some(Target::Card(target)));
        let previous_life = life(&game, player);
        settle(&mut game);
        assert_eq!(life(&game, player), expected);
        assert_eq!(
            game.hand_count(player),
            before + (previous_life - expected) as usize
        );
    }
}

#[test]
fn tainted_remedy_turns_only_opposing_life_gain_into_actual_loss() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let enchantment = put(&mut game, player, "Tainted Remedy", Zone::Hand);
    cast(&mut game, enchantment, None);
    settle(&mut game);
    let own = put(&mut game, player, "Revitalize", Zone::Hand);
    cast(&mut game, own, None);
    settle(&mut game);
    pass(&mut game);
    let theirs = put(&mut game, opponent, "Revitalize", Zone::Hand);
    cast(&mut game, theirs, None);
    settle(&mut game);
    assert_eq!(life(&game, player), 23);
    assert_eq!(life(&game, opponent), 17);
    assert_eq!(
        game.state.players[opponent.index()].life_gain_events_this_turn,
        0
    );
    assert_eq!(game.state.players[opponent.index()].life_lost_this_turn, 3);
}

#[test]
fn exquisite_firecraft_checks_live_spell_mastery_when_countered() {
    let player = Player::P0;
    let opponent = player.other();
    for reach_mastery in [false, true] {
        let mut game = scenario(player);
        put(&mut game, player, "Shock", Zone::Graveyard);
        put(&mut game, player, "Forest", Zone::Graveyard);
        put(&mut game, opponent, "Divination", Zone::Graveyard);
        let spell = put(&mut game, player, "Exquisite Firecraft", Zone::Hand);
        cast(&mut game, spell, Some(Target::Player(opponent)));
        pass(&mut game);
        let counter = put(&mut game, opponent, "Counterspell", Zone::Hand);
        cast(&mut game, counter, Some(Target::Spell(spell)));
        if reach_mastery {
            pass(&mut game);
            let instant = put(&mut game, player, "Revitalize", Zone::Hand);
            cast(&mut game, instant, None);
        }
        settle(&mut game);
        assert_eq!(life(&game, opponent), if reach_mastery { 16 } else { 20 });
    }
}

fn activate(game: &mut Game, card: CardId, ability: u16, target: Option<Target>) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
    if let Some(target) = target {
        act(game, Action::ChooseTarget { target });
    }
    finish_activation(game);
}

fn finish_activation(game: &mut Game) {
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

#[test]
fn chandra_uses_combat_damage_then_transforms_on_a_ping_and_keeps_all_loyalty_modes() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = put(
        &mut game,
        player,
        "Chandra, Fire of Kaladesh",
        Zone::Battlefield,
    );
    let exact_front = game.object_ref(source);
    let enemy = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    declare(&mut game, source);
    act(&mut game, Action::FinishBlockers);
    until(&mut game, |game| {
        game.state.step == Step::Main2 && game.actor() == Some(player)
    });
    assert_eq!(life(&game, opponent), 18);
    assert!(game.object_view(source).tapped);
    fund(&mut game, player);
    let nonred = put(&mut game, player, "Revitalize", Zone::Hand);
    cast(&mut game, nonred, None);
    settle(&mut game);
    assert!(game.object_view(source).tapped);
    let red = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, red, Some(Target::Player(opponent)));
    pass(&mut game);
    pass(&mut game);
    assert!(!game.object_view(source).tapped);
    assert_eq!(game.object_view(red).zone, Zone::Stack);
    settle(&mut game);
    activate(&mut game, source, 0, Some(Target::Player(opponent)));
    settle(&mut game);
    assert_eq!(game.object_view(source).name, "Chandra, Roaring Flame");
    assert_ne!(game.object_ref(source), exact_front);
    assert_eq!(game.counter_count(source, CounterKind::Loyalty), 4);
    assert_eq!(life(&game, opponent), 15);

    let mut plus = game.clone();
    activate(&mut plus, source, 0, Some(Target::Player(opponent)));
    settle(&mut plus);
    assert_eq!(life(&plus, opponent), 13);
    assert_eq!(plus.counter_count(source, CounterKind::Loyalty), 5);
    let mut minus = game.clone();
    activate(&mut minus, source, 1, Some(Target::Card(enemy)));
    settle(&mut minus);
    assert_eq!(minus.object_view(enemy).zone, Zone::Graveyard);
    assert_eq!(minus.counter_count(source, CounterKind::Loyalty), 2);

    game.add_counter(source, CounterKind::Loyalty, 3);
    activate(&mut game, source, 2, None);
    settle(&mut game);
    assert_eq!(life(&game, opponent), 9);
    let emblem = game
        .observe(opponent)
        .objects
        .into_iter()
        .find(|object| {
            object.zone == Zone::Command
                && object.card.name() == "@emblem/ori-chandra-roaring-flame"
        })
        .unwrap();
    assert_eq!(emblem.controller, opponent);
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    game.begin_step(Step::Upkeep);
    game.prepare_triggers();
    assert!(game.state.stack.is_empty());
    game.state.active = opponent;
    game.begin_step(Step::Upkeep);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(life(&game, opponent), 6);
}

#[test]
fn liliana_transforms_on_another_nontoken_death_and_her_back_modes_work() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let liliana = put(
        &mut game,
        player,
        "Liliana, Heretical Healer",
        Zone::Battlefield,
    );
    let ally = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    assert!(game.keywords(liliana).contains(Keywords::LIFELINK));
    game.move_object(foe, Zone::Graveyard);
    game.prepare_triggers();
    assert!(game.state.stack.is_empty());
    game.move_object(ally, Zone::Graveyard);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(
        game.object_view(liliana).name,
        "Liliana, Defiant Necromancer"
    );
    assert_eq!(game.counter_count(liliana, CounterKind::Loyalty), 3);
    let tokens: Vec<_> = game.controlled_token_ids(player).collect();
    assert_eq!(tokens.len(), 1);
    let zombie = game.object_view(tokens[0]);
    assert_eq!((zombie.power, zombie.toughness, zombie.colors), (2, 2, 4));
    assert!(game.has_subtype(tokens[0], "Zombie"));

    let mut discard = game.clone();
    let own = put(&mut discard, player, "Forest", Zone::Hand);
    let theirs = put(&mut discard, opponent, "Island", Zone::Hand);
    activate(&mut discard, liliana, 0, None);
    pass(&mut discard);
    pass(&mut discard);
    act(&mut discard, Action::Discard { card: own });
    act(&mut discard, Action::Discard { card: theirs });
    settle(&mut discard);
    assert_eq!(discard.object_view(own).zone, Zone::Graveyard);
    assert_eq!(discard.object_view(theirs).zone, Zone::Graveyard);
    assert_eq!(discard.counter_count(liliana, CounterKind::Loyalty), 5);

    let mut reanimate = game.clone();
    act(
        &mut reanimate,
        Action::AnnounceActivate {
            card: liliana,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    reject(
        &mut reanimate,
        Action::ChooseSourceCounterAmount { amount: 1 },
    );
    act(
        &mut reanimate,
        Action::ChooseSourceCounterAmount { amount: 2 },
    );
    reject(
        &mut reanimate,
        Action::ChooseTarget {
            target: Target::Card(foe),
        },
    );
    act(
        &mut reanimate,
        Action::ChooseTarget {
            target: Target::Card(ally),
        },
    );
    finish_activation(&mut reanimate);
    settle(&mut reanimate);
    assert_eq!(reanimate.object_view(ally).zone, Zone::Battlefield);
    assert_eq!(reanimate.counter_count(liliana, CounterKind::Loyalty), 1);

    game.add_counter(liliana, CounterKind::Loyalty, 5);
    activate(&mut game, liliana, 2, None);
    settle(&mut game);
    assert!(game.observe(player).objects.iter().any(|object| {
        object.zone == Zone::Command
            && object.card.name() == "@emblem/ori-liliana-defiant-necromancer"
    }));
    let stolen = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    game.move_object(stolen, Zone::Graveyard);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.object_view(stolen).zone, Zone::Graveyard);
    game.begin_step(Step::End);
    game.prepare_triggers();
    settle(&mut game);
    let returned = game.object_view(stolen);
    assert_eq!(
        (returned.zone, returned.owner, returned.controller),
        (Zone::Battlefield, opponent, player)
    );
}

#[test]
fn erebos_remains_indestructible_until_an_opponent_has_a_creature_and_can_recur() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let titan = put(&mut game, player, "Erebos's Titan", Zone::Battlefield);
    put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    assert!(game.keywords(titan).contains(Keywords::INDESTRUCTIBLE));
    let rival = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    assert!(!game.keywords(titan).contains(Keywords::INDESTRUCTIBLE));
    game.move_object(titan, Zone::Graveyard);
    game.move_object(rival, Zone::Graveyard);
    let own = put(&mut game, player, "Grizzly Bears", Zone::Graveyard);
    game.move_object(own, Zone::Exile);
    game.prepare_triggers();
    assert!(game.state.stack.is_empty());
    let discard = put(&mut game, player, "Swamp", Zone::Hand);
    let spell = put(&mut game, player, "Necromantic Summons", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(rival)));
    pass(&mut game);
    pass(&mut game);
    assert_eq!(game.object_view(rival).controller, player);
    pass(&mut game);
    pass(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::DeclineEffectPayment);
    settle(&mut decline);
    assert_eq!(decline.object_view(titan).zone, Zone::Graveyard);
    act(&mut game, Action::Discard { card: discard });
    settle(&mut game);
    assert_eq!(game.object_view(titan).zone, Zone::Hand);
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
}

#[test]
fn flameshadow_copies_a_departed_nontoken_and_exiles_the_copy_at_the_next_end_step() {
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Flameshadow Conjuring", Zone::Hand);
    cast(&mut game, source, None);
    settle(&mut game);
    let entrant = put(&mut game, player, "Bear Cub", Zone::Hand);
    fund(&mut game, player);
    cast(&mut game, entrant, None);
    pass(&mut game);
    pass(&mut game);
    let bounce = put(&mut game, player, "Unsummon", Zone::Hand);
    if game.actor() != Some(player) {
        pass(&mut game);
    }
    cast(&mut game, bounce, Some(Target::Card(entrant)));
    for _ in 0..4 {
        pass(&mut game);
    }
    assert_eq!(game.object_view(entrant).zone, Zone::Hand);
    let mut decline = game.clone();
    act(&mut decline, Action::DeclineResolutionMana);
    settle(&mut decline);
    assert_eq!(decline.controlled_token_ids(player).count(), 0);
    act(
        &mut game,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 1, 0, 0],
        },
    );
    settle(&mut game);
    let copies: Vec<_> = game.controlled_token_ids(player).collect();
    assert_eq!(copies.len(), 1);
    assert_eq!(game.object_view(copies[0]).name, "Bear Cub");
    assert!(game.keywords(copies[0]).contains(Keywords::HASTE));
    game.move_object(source, Zone::Graveyard);
    game.begin_step(Step::End);
    game.prepare_triggers();
    settle(&mut game);
    assert!(!game.on_battlefield(copies[0]));
}

#[test]
fn moonglove_gives_deathtouch_and_the_dying_creatures_controller_loses_life() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let blocker = put(&mut game, opponent, "Colossal Dreadmaw", Zone::Battlefield);
    let trick = put(&mut game, player, "Touch of Moonglove", Zone::Hand);
    declare(&mut game, source);
    act(
        &mut game,
        Action::Block {
            attacker: source,
            blocker,
        },
    );
    act(&mut game, Action::FinishBlockers);
    assert_eq!(game.actor(), Some(player));
    fund(&mut game, player);
    cast(&mut game, trick, Some(Target::Card(source)));
    settle(&mut game);
    assert_eq!(game.object_view(source).power, 3);
    assert!(game.keywords(source).contains(Keywords::DEATHTOUCH));
    until(&mut game, |game| life(game, opponent) == 18);
    assert_eq!(game.object_view(blocker).zone, Zone::Graveyard);
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
}

#[test]
fn black_spell_mastery_regenerates_other_creatures_and_adds_counters_during_entry() {
    let player = Player::P0;
    let opponent = player.other();
    for mastery in [false, true] {
        let mut game = scenario(player);
        put(&mut game, player, "Shock", Zone::Graveyard);
        if mastery {
            put(&mut game, player, "Divination", Zone::Graveyard);
        }
        let dead = put(&mut game, opponent, "Hill Giant", Zone::Graveyard);
        let summons = put(&mut game, player, "Necromantic Summons", Zone::Hand);
        cast(&mut game, summons, Some(Target::Card(dead)));
        settle(&mut game);
        assert_eq!(game.object_view(dead).controller, player);
        assert_eq!(
            game.counter_count(dead, CounterKind::PlusOne),
            if mastery { 2 } else { 0 }
        );

        // The resolved Summons is a second card now. Remove it to restore
        // the original mastery boundary for the independent regeneration test.
        game.move_object(summons, Zone::Exile);
        let other = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let target = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
        fund(&mut game, player);
        let dabbling = put(&mut game, player, "Dark Dabbling", Zone::Hand);
        cast(&mut game, dabbling, Some(Target::Card(target)));
        settle(&mut game);
        assert_eq!(game.hand_count(player), 1);
        let batch = [target, other, dead].map(|id| game.object_ref(id));
        game.destroy_objects_outcome(batch);
        assert!(game.on_battlefield(target));
        for own in [other, dead] {
            assert_eq!(game.on_battlefield(own), mastery);
        }
    }
}
