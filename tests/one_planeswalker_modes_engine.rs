//! Shared loyalty costs and announcement-time allocation used by ONE planeswalkers.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const PLAYER_TARGET: TargetPlan = TargetPlan::Single(TargetSpec::one(TargetRule::Player {
    opponent_only: false,
}));
const ACTIVATE: ActivatedAbility = ActivatedAbility {
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cycling: false,
    exhaust: false,
    once_per_turn: false,
    sorcery: true,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
};
const MILL_DRAW: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost {
        loyalty: Some(-2),
        ..ActivationCost::ZERO
    },
    targets: PLAYER_TARGET,
    program: &[
        Instruction::Mill(PlayerSet::Targeted, MillAmount::Fixed(3)),
        Instruction::IfAmountAtLeast {
            value: AmountValue::Stat(StatValue::LargestGraveyard),
            minimum: 20,
            skip: 2,
        },
        Instruction::Draw(PlayerSet::Controller, 3),
        Instruction::Skip(1),
        Instruction::Draw(PlayerSet::Controller, 1),
    ],
    ..ACTIVATE
};
const MILL_X: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost {
        loyalty: Some(0),
        ..ActivationCost::ZERO
    },
    targets: PLAYER_TARGET,
    program: &[
        Instruction::SourceCounterCost {
            kind: CounterKind::Loyalty,
        },
        Instruction::Mill(
            PlayerSet::Targeted,
            MillAmount::Amount(AmountValue::Multiple {
                value: &AmountValue::ChosenX,
                factor: 3,
            }),
        ),
    ],
    ..ACTIVATE
};
const JACE: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[MILL_DRAW, MILL_X],
    ..CardRules::EMPTY
};

const DIVIDE: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            loyalty: Some(-4),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Single(TargetSpec {
            rule: TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1 | 64,
                relation: -1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            min: 0,
            max: usize::MAX,
        }),
        program: &[Instruction::DamageDividedScaled(
            AmountValue::GreatestCreaturePower(CreatureFilter {
                relation: 0,
                other: false,
                subtype: None,
                keyword: Keywords::NONE,
                attacking: false,
                tokens: None,
                artifact: false,
            }),
        )],
        ..ACTIVATE
    }],
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn walker(game: &mut Game, player: Player) -> CardId {
    let id = put(
        game,
        player,
        "Ajani, Caller of the Pride",
        Zone::Battlefield,
    );
    game.add_counter(id, CounterKind::Loyalty, 5);
    id
}

fn announce(game: &mut Game, id: CardId, index: u16) {
    act(
        game,
        Action::AnnounceActivate {
            card: id,
            ability: index,
            counter_payment: Counters::default(),
        },
    );
}

fn target(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
}

fn finish_targets(game: &mut Game) {
    if matches!(game.state.pending, Pending::Targets { .. }) {
        act(game, Action::FinishTargets);
    }
}

fn graveyard_count(game: &Game, player: Player) -> usize {
    game.state
        .objects
        .iter()
        .filter(|card| card.owner == player && card.zone == Zone::Graveyard)
        .count()
}

#[test]
fn mill_checks_the_largest_graveyard_after_the_move_and_draws_only_once() {
    let _rules = fixture_rules::activate(&[(named("Ajani, Caller of the Pride"), &JACE)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        for (ours, theirs, draws) in [(12, 16, 1), (0, 17, 3), (20, 0, 3), (20, 17, 3)] {
            let mut game = scenario(player);
            let source = walker(&mut game, player);
            for (owner, amount) in [(player, ours), (opponent, theirs)] {
                for _ in 0..amount {
                    put(&mut game, owner, "Forest", Zone::Graveyard);
                }
            }
            announce(&mut game, source, 0);
            target(&mut game, Target::Player(opponent));
            finish_targets(&mut game);
            pay(&mut game);
            assert_eq!(game.counter_count(source, CounterKind::Loyalty), 3);
            settle(&mut game);
            assert_eq!(graveyard_count(&game, opponent), theirs + 3);
            assert_eq!(game.hand_count(player), draws, "{ours}/{theirs}");
        }
    }
}

#[test]
fn variable_loyalty_mill_accepts_zero_and_copies_the_paid_x_without_spending_loyalty_again() {
    let _rules = fixture_rules::activate(&[(named("Ajani, Caller of the Pride"), &JACE)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let walker = walker(&mut game, player);
    let camera = put(
        &mut game,
        player,
        "Peter Parker's Camera",
        Zone::Battlefield,
    );
    game.add_counter(camera, CounterKind::Film, 1);
    for _ in 0..6 {
        put(&mut game, opponent, "Forest", Zone::Library);
    }

    announce(&mut game, walker, 1);
    reject(&mut game, Action::ChooseSourceCounterAmount { amount: 6 });
    let mut zero = game.clone();
    act(&mut zero, Action::ChooseSourceCounterAmount { amount: 0 });
    target(&mut zero, Target::Player(opponent));
    finish_targets(&mut zero);
    pay(&mut zero);
    settle(&mut zero);
    assert_eq!(graveyard_count(&zero, opponent), 0);
    assert_eq!(zero.counter_count(walker, CounterKind::Loyalty), 5);

    act(&mut game, Action::ChooseSourceCounterAmount { amount: 2 });
    target(&mut game, Target::Player(opponent));
    finish_targets(&mut game);
    pay(&mut game);
    let original = game.state.stack.last().unwrap().id;
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 3);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: camera,
            ability: 0,
            counter_payment: Counters::of(CounterKind::Film, 1),
        },
    );
    target(&mut game, Target::Stack(original));
    finish_targets(&mut game);
    pay(&mut game);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    if game.legal_actions().contains(&Action::FinishStackTargets) {
        act(&mut game, Action::FinishStackTargets);
    }
    assert!(game.state.stack.last().unwrap().is_copy);
    assert_eq!(game.state.stack.last().unwrap().loyalty_x, Some(2));
    settle(&mut game);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 3);
    assert_eq!(graveyard_count(&game, opponent), 12);
}

#[test]
fn divided_damage_can_omit_positive_x_targets_and_drops_only_an_illegal_share() {
    let _rules = fixture_rules::activate(&[(named("Ajani, Caller of the Pride"), &DIVIDE)]);
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let walker = walker(&mut game, player);
    let biggest = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let recipient = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let doomed_target = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let non_target = put(&mut game, opponent, "Prophetic Prism", Zone::Battlefield);
    announce(&mut game, walker, 0);
    assert_eq!(
        game.state
            .announcing
            .as_ref()
            .unwrap()
            .item
            .announced_division
            .as_deref(),
        Some(&3)
    );

    let mut omit = game.clone();
    act(&mut omit, Action::FinishTargets);
    pay(&mut omit);
    settle(&mut omit);
    assert_eq!(omit.counter_count(walker, CounterKind::Loyalty), 1);
    assert_eq!(omit.object_view(recipient).damage, 0);

    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(non_target),
        },
    );
    target(&mut game, Target::Card(recipient));
    target(&mut game, Target::Card(doomed_target));
    finish_targets(&mut game);
    reject(&mut game, Action::AllocateTargetAmount { amount: 0 });
    reject(&mut game, Action::AllocateTargetAmount { amount: 3 });
    act(&mut game, Action::AllocateTargetAmount { amount: 1 });
    act(&mut game, Action::AllocateTargetAmount { amount: 2 });
    pay(&mut game);
    game.move_object(biggest, Zone::Graveyard);
    game.move_object(doomed_target, Zone::Exile);
    game.move_object(doomed_target, Zone::Battlefield);
    settle(&mut game);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 1);
    assert_eq!(game.object_view(recipient).damage, 1);
    assert_eq!(game.object_view(doomed_target).damage, 0);
}
