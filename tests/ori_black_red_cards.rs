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
        match game.state.pending {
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
