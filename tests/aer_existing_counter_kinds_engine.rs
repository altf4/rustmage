//! A targeted combat trigger places one counter of every currently existing kind.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const PLUNDERER: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PlayerDamaged {
            subject: DamageSubject::Source,
            combat_only: true,
            opponent_only: false,
            one_or_more: false,
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Union(&[
            TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 0,
                relation: -1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            TargetRule::Player {
                opponent_only: false,
            },
        ]))),
        program: &[Instruction::AddOneCounterOfEachKindToTarget],
    }],
    ..CardRules::EMPTY
};

const OBSERVER: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::CountersPlacedOnRecipientByYou,
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::Proliferated(CastRelation::You),
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 10)],
        },
    ],
    ..CardRules::EMPTY
};

fn fixtures() -> [(Card, &'static CardRules); 2] {
    [
        (Card::GrizzlyBears, &PLUNDERER),
        (Card::from_name("Arcane Signet").unwrap(), &OBSERVER),
    ]
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn advance(game: &mut Game, ready: impl Fn(&Game) -> bool) {
    for _ in 0..24 {
        if ready(game) {
            return;
        }
        choose(game, |action| {
            matches!(action, Action::Pass | Action::FinishBlockers)
        });
    }
    panic!("combat did not reach the expected decision");
}

fn attack_player(game: &mut Game, source: CardId, target: Target) -> Action {
    advance(game, |game| game.state.pending == Pending::Attackers);
    act(game, Action::Attack { card: source });
    act(game, Action::FinishAttackers);
    let choose_target = Action::ChooseTarget { target };
    advance(game, |game| game.legal_actions().contains(&choose_target));
    choose_target
}

#[test]
fn combat_trigger_gives_one_of_each_permanent_counter_kind_in_one_event() {
    let _fixture = fixture_rules::activate(&fixtures());
    let player = Player::P0;
    let mut game = scenario(player);
    let attacker = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let target = put(&mut game, player.other(), "Mind Stone", Zone::Battlefield);
    game.add_counter(target, CounterKind::PlusOne, 2);
    game.add_counter(target, CounterKind::Charge, 4);
    put(&mut game, player, "Arcane Signet", Zone::Battlefield);
    let choose_target = attack_player(&mut game, attacker, Target::Card(target));
    act(&mut game, choose_target);
    pass_pair(&mut game);
    assert_eq!(game.state.pending, Pending::Priority);
    settle(&mut game);
    assert_eq!(game.counter_count(target, CounterKind::PlusOne), 3);
    assert_eq!(game.counter_count(target, CounterKind::Charge), 5);
    assert_eq!(game.counter_count(target, CounterKind::Loyalty), 0);
    assert_eq!(game.state.players[player.index()].life, 21);
    assert_eq!(game.state.players[player.other().index()].life, 18);
}

#[test]
fn an_undamaged_player_gets_each_kind_through_player_counter_replacements() {
    let _fixture = fixture_rules::activate(&fixtures());
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let attacker = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    put(
        &mut game,
        player,
        "Vorinclex, Monstrous Raider",
        Zone::Battlefield,
    );
    put(&mut game, player, "Arcane Signet", Zone::Battlefield);
    for recipient in [player, opponent] {
        game.state.players[recipient.index()].add_player_counter(PlayerCounterKind::Energy, 4);
        game.state.players[recipient.index()].add_player_counter(PlayerCounterKind::Poison, 1);
    }

    let choose_self = attack_player(&mut game, attacker, Target::Player(player));
    let choose_opponent = Action::ChooseTarget {
        target: Target::Player(opponent),
    };
    assert!(game.legal_actions().contains(&choose_opponent));
    let checkpoint = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == choose_self)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, choose_self);
    assert_eq!(game.snapshot(), indexed.snapshot());
    settle(&mut game);
    assert_eq!(
        game.state.players[player.index()].player_counter(PlayerCounterKind::Energy),
        6
    );
    assert_eq!(
        game.state.players[player.index()].player_counter(PlayerCounterKind::Poison),
        3
    );
    assert_eq!(
        game.state.players[player.index()].player_counter(PlayerCounterKind::Experience),
        0
    );
    assert_eq!(game.state.players[player.index()].life, 21);
    assert_eq!(
        game.state.players[opponent.index()].player_counter(PlayerCounterKind::Energy),
        4
    );
    assert_eq!(game.state.players[opponent.index()].life, 18);

    indexed.restore(&checkpoint).unwrap();
    act(&mut indexed, choose_opponent);
    settle(&mut indexed);
    assert_eq!(
        indexed.state.players[player.index()].player_counter(PlayerCounterKind::Energy),
        4
    );
    assert_eq!(
        indexed.state.players[opponent.index()].player_counter(PlayerCounterKind::Energy),
        6
    );
    assert_eq!(
        indexed.state.players[opponent.index()].player_counter(PlayerCounterKind::Poison),
        3
    );
    assert_eq!(indexed.state.players[player.index()].life, 21);
}

#[test]
fn a_permanent_can_gain_its_first_kind_between_targeting_and_resolution() {
    let _fixture = fixture_rules::activate(&fixtures());
    let player = Player::P0;
    let mut game = scenario(player);
    let attacker = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let target = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let veil = put(&mut game, player, "Snakeskin Veil", Zone::Hand);
    let blink = put(&mut game, player, "Cloudshift", Zone::Hand);
    let forest = put(&mut game, player, "Forest", Zone::Battlefield);
    let plains = put(&mut game, player, "Plains", Zone::Battlefield);
    let target_action = attack_player(&mut game, attacker, Target::Card(target));
    act(&mut game, target_action);

    let mut empty = game.clone();
    settle(&mut empty);
    assert_eq!(empty.counter_count(target, CounterKind::PlusOne), 0);

    let mut changed = game.clone();
    choose(
        &mut changed,
        |action| matches!(action, Action::ActivateMana { card, .. } if *card == forest),
    );
    cast(&mut changed, veil, Some(Target::Card(target)));
    settle(&mut changed);
    assert_eq!(changed.counter_count(target, CounterKind::PlusOne), 2);

    let before = game.object_ref(target);
    choose(
        &mut game,
        |action| matches!(action, Action::ActivateMana { card, .. } if *card == plains),
    );
    cast(&mut game, blink, Some(Target::Card(target)));
    pass_pair(&mut game);
    assert_ne!(game.object_ref(target), before);
    choose(
        &mut game,
        |action| matches!(action, Action::ActivateMana { card, .. } if *card == forest),
    );
    cast(&mut game, veil, Some(Target::Card(target)));
    settle(&mut game);
    assert_eq!(game.counter_count(target, CounterKind::PlusOne), 1);
}

#[test]
fn a_battle_is_a_permanent_target_and_keeps_existing_placement_restrictions() {
    let _fixture = fixture_rules::activate(&fixtures());
    let player = Player::P0;
    for prohibited in [false, true] {
        let mut game = scenario(player);
        let attacker = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let battle = spawn(
            &mut game,
            player,
            Card::from_name("@fixture/siege-front").unwrap(),
            Zone::Battlefield,
        );
        game.set_battle_protector(game.object_ref(battle), player.other());
        game.add_counter(battle, CounterKind::Defense, 3);
        game.add_counter(battle, CounterKind::Charge, 1);
        let artifact = put(&mut game, player, "Mind Stone", Zone::Battlefield);
        game.add_counter(artifact, CounterKind::Charge, 1);
        let target = if prohibited {
            put(&mut game, player.other(), "Solemnity", Zone::Battlefield);
            artifact
        } else {
            battle
        };
        let choose_target = attack_player(&mut game, attacker, Target::Card(target));
        act(&mut game, choose_target);
        settle(&mut game);
        assert_eq!(
            game.counter_count(battle, CounterKind::Defense),
            if prohibited { 3 } else { 4 }
        );
        assert_eq!(
            game.counter_count(battle, CounterKind::Charge),
            if prohibited { 1 } else { 2 }
        );
        assert_eq!(game.counter_count(artifact, CounterKind::Charge), 1);
    }
}
