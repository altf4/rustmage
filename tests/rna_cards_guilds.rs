//! Actual-card scenarios for Ravnica Allegiance green, Gruul and Simic rules.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn advance_until(game: &mut Game, ready: impl Fn(&Game) -> bool) {
    for _ in 0..40 {
        if ready(game) {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass
                    | Action::PutTrigger { .. }
                    | Action::FinishAttackers
                    | Action::FinishBlockers
            )
        });
    }
    panic!("RNA guild scenario did not reach its expected decision");
}

fn activate(game: &mut Game, card: CardId, ability: u16, targets: &[Target]) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
    if matches!(game.state.pending, Pending::ActivationCost { .. }) {
        choose(game, |action| {
            matches!(action, Action::ChooseActivationCost { .. })
        });
    }
    for &target in targets {
        act(game, Action::ChooseTarget { target });
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

#[test]
fn riot_creatures_choose_either_mode_and_arynx_pumps() {
    let player = Player::P0;
    for (name, base, trample) in [
        ("Frenzied Arynx", 3, true),
        ("Rampaging Rendhorn", 4, false),
        ("Wrecking Beast", 6, true),
        ("Zhur-Taa Goblin", 2, false),
    ] {
        let mut game = scenario(player);
        let source = put(&mut game, player, name, Zone::Hand);
        cast(&mut game, source, None);
        pass_pair(&mut game);
        let mut countered = game.clone();
        act(&mut countered, Action::ChooseEntryRiot { counter: true });
        assert_eq!(stats(&countered, source), (base + 1, base + 1), "{name}");
        assert_eq!(countered.counter_count(source, CounterKind::PlusOne), 1);
        assert!(!countered.keywords(source).contains(Keywords::HASTE));
        act(&mut game, Action::ChooseEntryRiot { counter: false });
        assert_eq!(stats(&game, source), (base, base), "{name}");
        assert!(game.keywords(source).contains(Keywords::HASTE));
        assert_eq!(game.keywords(source).contains(Keywords::TRAMPLE), trample);
        if name == "Frenzied Arynx" {
            activate(&mut game, source, 0, &[]);
            settle(&mut game);
            assert_eq!(stats(&game, source), (6, 3));
        }
    }
}

#[test]
fn adapt_changes_the_exact_creature_and_trollbred_checks_live_recipient_counters() {
    let player = Player::P0;
    for (name, base, amount) in [
        ("Aeromunculus", (2, 3), 1),
        ("Sauroform Hybrid", (2, 2), 4),
        ("Trollbred Guardian", (5, 5), 2),
    ] {
        let mut game = scenario(player);
        let source = put(&mut game, player, name, Zone::Battlefield);
        let friend = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let enemy = put(
            &mut game,
            player.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        );
        game.add_counter(enemy, CounterKind::PlusOne, 1);
        game.add_counter(friend, CounterKind::Charge, 1);
        activate(&mut game, source, 0, &[]);
        settle(&mut game);
        assert_eq!(
            stats(&game, source),
            (base.0 + amount, base.1 + amount),
            "{name}"
        );
        activate(&mut game, source, 0, &[]);
        settle(&mut game);
        assert_eq!(
            game.counter_count(source, CounterKind::PlusOne),
            amount as u64
        );
        if name == "Aeromunculus" {
            assert!(game.keywords(source).contains(Keywords::FLYING));
        }
        if name == "Trollbred Guardian" {
            assert!(game.keywords(source).contains(Keywords::TRAMPLE));
            assert!(!game.keywords(friend).contains(Keywords::TRAMPLE));
            game.add_counter(friend, CounterKind::PlusOne, 1);
            assert!(game.keywords(friend).contains(Keywords::TRAMPLE));
            assert!(!game.keywords(enemy).contains(Keywords::TRAMPLE));
            game.pay_counters(friend, &Counters::of(CounterKind::PlusOne, 1));
            assert!(!game.keywords(friend).contains(Keywords::TRAMPLE));
        }
    }
}

#[test]
fn scuttlegator_keeps_defender_and_can_attack_with_a_plus_one_counter() {
    let player = Player::P1;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Scuttlegator", Zone::Battlefield);
    put(&mut game, player, "Bear Cub", Zone::Battlefield);
    game.add_counter(source, CounterKind::Charge, 1);
    let attack = Action::Attack { card: source };
    let mut other_counter = game.clone();
    other_counter.begin_step(Step::BeginCombat);
    other_counter.give_priority();
    advance_until(&mut other_counter, |game| {
        game.state.pending == Pending::Attackers
    });
    reject(&mut other_counter, attack.clone());

    game.state.players[player.index()].mana = [0, 1, 0, 0, 1, 6];
    activate(&mut game, source, 0, &[]);
    settle(&mut game);
    assert_eq!(stats(&game, source), (9, 9));
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    assert!(game.keywords(source).contains(Keywords::DEFENDER));
    game.begin_step(Step::BeginCombat);
    game.give_priority();
    advance_until(&mut game, |game| game.state.pending == Pending::Attackers);
    act(&mut game, attack);
}

#[test]
fn axebane_and_rubble_creatures_keep_printed_stats_and_blocking_rules() {
    let player = Player::P0;
    let mut game = scenario(player);
    let beast = put(&mut game, player, "Axebane Beast", Zone::Hand);
    cast(&mut game, beast, None);
    settle(&mut game);
    assert_eq!(stats(&game, beast), (3, 4));
    assert!(game.object_view(beast).has_subtype("Beast"));
    assert!(!game.object_has_rules_abilities(beast));
    let ceratok = put(&mut game, player, "Enraged Ceratok", Zone::Battlefield);
    let runner = put(&mut game, player, "Rubblebelt Runner", Zone::Battlefield);
    let small = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let token = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    game.state.objects[token as usize].copy_kind = CopyKind::Token;
    assert!(!game.can_block_pair(small, ceratok));
    game.add_counter(small, CounterKind::PlusOne, 1);
    assert!(game.can_block_pair(small, ceratok));
    assert!(game.can_block_pair(small, runner));
    assert!(!game.can_block_pair(token, runner));

    for (color, mana) in [
        (ChoiceColor::Red, [0, 0, 0, 1, 0, 2]),
        (ChoiceColor::Green, [0, 0, 0, 0, 1, 2]),
    ] {
        let mut hybrid = scenario(player);
        let slinger = put(&mut hybrid, player, "Rubble Slinger", Zone::Hand);
        hybrid.state.players[player.index()].mana = mana;
        let flier = put(&mut hybrid, player.other(), "Wind Drake", Zone::Battlefield);
        act(&mut hybrid, Action::AnnounceCast { card: slinger });
        if matches!(hybrid.state.pending, Pending::SpellCost { .. }) {
            choose(&mut hybrid, |action| {
                matches!(action, Action::ChooseSpellCost { .. })
            });
        }
        pay(&mut hybrid);
        settle(&mut hybrid);
        assert_eq!(stats(&hybrid, slinger), (2, 3));
        assert_eq!(hybrid.state.players[player.index()].mana[color.index()], 0);
        assert!(hybrid.can_block_pair(slinger, flier));
    }
}

#[test]
fn off_color_creature_activations_apply_until_cleanup() {
    let player = Player::P1;
    for (name, color, amount, power, toughness, keywords) in [
        (
            "Gravel-Hide Goblin",
            ChoiceColor::Green,
            4,
            4,
            3,
            Keywords::NONE,
        ),
        (
            "Steeple Creeper",
            ChoiceColor::Blue,
            4,
            4,
            2,
            Keywords::FLYING,
        ),
        (
            "Twilight Panther",
            ChoiceColor::Black,
            1,
            1,
            2,
            Keywords::DEATHTOUCH,
        ),
    ] {
        let mut game = scenario(player);
        let source = put(&mut game, player, name, Zone::Battlefield);
        let original = stats(&game, source);
        let mut insufficient = game.clone();
        insufficient.state.players[player.index()].mana[color.index()] = 0;
        reject(
            &mut insufficient,
            Action::AnnounceActivate {
                card: source,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        let mut pool = [0; 6];
        pool[color.index()] = 1;
        pool[5] = amount - 1;
        game.state.players[player.index()].mana = pool;
        activate(&mut game, source, 0, &[]);
        settle(&mut game);
        assert_eq!(stats(&game, source), (power, toughness));
        assert!(game.keywords(source).contains(keywords));
        assert_eq!(game.state.players[player.index()].mana, [0; 6]);
        game.begin_step(Step::End);
        game.give_priority();
        advance_until(&mut game, |game| game.state.active != player);
        assert_eq!(stats(&game, source), original);
        if keywords != Keywords::NONE {
            assert!(!game.keywords(source).contains(keywords));
        }
    }
}

#[test]
fn forerunners_and_tower_defense_freeze_the_current_creature_sets() {
    let player = Player::P0;
    let mut game = scenario(player);
    let ally = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, player.other(), "Wind Drake", Zone::Battlefield);
    let source = put(&mut game, player, "End-Raze Forerunners", Zone::Hand);
    cast(&mut game, source, None);
    settle(&mut game);
    assert_eq!(stats(&game, source), (7, 7));
    assert_eq!(stats(&game, ally), (4, 4));
    assert_eq!(stats(&game, enemy), (2, 2));
    assert!(
        game.keywords(ally)
            .contains(Keywords::TRAMPLE.union(Keywords::VIGILANCE))
    );
    assert!(game.keywords(source).contains(Keywords::HASTE));
    let late = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    assert_eq!(stats(&game, late), (2, 2));
    let defense = put(&mut game, player, "Tower Defense", Zone::Hand);
    cast(&mut game, defense, None);
    settle(&mut game);
    assert_eq!(stats(&game, late), (2, 7));
    assert_eq!(stats(&game, ally), (4, 9));
    assert_eq!(stats(&game, enemy), (2, 2));
    assert!(game.can_block_pair(late, enemy));
    let later = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    assert_eq!(stats(&game, later), (2, 2));
    assert!(!game.can_block_pair(later, enemy));
}

#[test]
fn brushstrider_boar_and_stony_strength_use_current_entry_and_target_facts() {
    let player = Player::P0;
    let mut game = scenario(player);
    let boar = put(&mut game, player, "Territorial Boar", Zone::Battlefield);
    let brushstrider = put(&mut game, player, "Sylvan Brushstrider", Zone::Hand);
    cast(&mut game, brushstrider, None);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 22);
    assert_eq!(stats(&game, boar), (2, 2));
    let large = put(&mut game, player, "Colossal Dreadmaw", Zone::Hand);
    cast(&mut game, large, None);
    settle(&mut game);
    assert_eq!(stats(&game, boar), (3, 3));
    assert!(game.keywords(boar).contains(Keywords::VIGILANCE));
    game.state.objects[boar as usize].tapped = true;
    let strength = put(&mut game, player, "Stony Strength", Zone::Hand);
    cast(&mut game, strength, Some(Target::Card(boar)));
    settle(&mut game);
    assert_eq!(stats(&game, boar), (4, 4));
    assert!(!game.object_view(boar).tapped);
}
