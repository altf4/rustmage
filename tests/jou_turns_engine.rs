//! Extra turns calculated from the exact receipt for removing all counters.
use crate::support::*;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const SAGE: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::ZERO,
        TargetPlan::NONE,
        &[
            Instruction::AllSourceCounterCost {
                kind: CounterKind::PlusOne,
            },
            Instruction::ExtraTurns(AmountValue::Divided {
                value: &AmountValue::PaidSourceCounterQuantity(CounterKind::PlusOne),
                divisor: std::num::NonZeroU16::new(5).unwrap(),
            }),
        ],
    )],
    ..CardRules::EMPTY
};
const SKIP: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SkipExtraTurns],
    }],
    ..CardRules::EMPTY
};
const COPY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::ABILITY)),
        &[Instruction::COPY_TARGET_ABILITY],
    ),
    ..CardRules::EMPTY
};

fn rules() -> fixture_rules::Guard {
    fixture_rules::activate(&[
        (Card::HillGiant, &SAGE),
        (Card::from_name("Grizzly Bears").unwrap(), &SKIP),
        (Card::from_name("Opt").unwrap(), &COPY),
    ])
}

fn activate(card: CardId) -> Action {
    Action::Activate {
        card,
        ability: 0,
        target: None,
        payment: [0; 6],
        counter_payment: Counters::default(),
    }
}

fn fork(game: &mut Game, action: Action) {
    let actor = game.actor().unwrap();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    let before = game.snapshot();
    let mut branch = game.clone();
    branch.apply_index(actor, game.revision(), index).unwrap();
    act(game, action.clone());
    assert_eq!(branch.snapshot(), game.snapshot());
    branch.restore(&before).unwrap();
    act(&mut branch, action);
    assert_eq!(branch.snapshot(), game.snapshot());
}

fn advance(game: &mut Game) {
    game.state.step = Step::End;
    game.give_priority();
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn receipt(game: &Game, count: u64) {
    let paid = game
        .state
        .stack
        .last()
        .unwrap()
        .source_counter_payment
        .unwrap();
    assert!(paid.paid);
    assert_eq!(paid.kind, CounterKind::PlusOne);
    assert_eq!(paid.amount, count);
}

#[test]
fn remove_all_including_zero_uses_only_the_committed_payment() {
    let _scope = rules();
    for count in [0, 3, 5, 12, u64::MAX] {
        let mut game = scenario(P);
        let card = spawn(&mut game, P, Card::HillGiant, Zone::Battlefield);
        game.add_counter(card, CounterKind::PlusOne, count);
        game.add_counter(card, CounterKind::Quest, 1);
        let mut invalid = Counters::default();
        invalid.add(CounterKind::PlusOne, 1);
        reject(
            &mut game,
            Action::AnnounceActivate {
                card,
                ability: 0,
                counter_payment: invalid,
            },
        );
        fork(&mut game, activate(card));
        receipt(&game, count);
        assert_eq!(game.counter_count(card, CounterKind::PlusOne), 0);
        assert_eq!(game.counter_count(card, CounterKind::Quest), 1);
        assert!(game.state.turn_schedule.is_none());
        // Zero remains a legal repeatable payment. Policy must eventually pass.
        let actions = game.legal_actions();
        assert!(actions.contains(&activate(card)));
        let next = rustmage::policy::smoke_index(&game, &actions);
        assert_eq!(actions[next], Action::Pass);
        game.add_counter(card, CounterKind::PlusOne, 19);
        let mut departed = game.clone();
        departed.move_object(card, Zone::Graveyard);
        for branch in [&mut game, &mut departed] {
            settle(branch);
            let schedule = branch.observe(Q).turn_schedule;
            if count < 5 {
                assert!(schedule.is_none());
            } else {
                let schedule = schedule.unwrap();
                assert_eq!(schedule.normal_successor, Q);
                assert!(schedule.current.is_none());
                assert_eq!(schedule.pending.len(), 1);
                assert_eq!(schedule.pending[0].player, P);
                assert_eq!(schedule.pending[0].count, count / 5);
            }
        }
    }
}

#[test]
fn copied_activation_inherits_the_receipt_and_countering_does_not_refund_it() {
    let _scope = rules();
    let mut game = scenario(P);
    let card = spawn(&mut game, P, Card::HillGiant, Zone::Battlefield);
    game.add_counter(card, CounterKind::PlusOne, 12);
    act(
        &mut game,
        Action::AnnounceActivate {
            card,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    reject(
        &mut game,
        Action::PayCosts {
            payment: [1, 0, 0, 0, 0, 0],
        },
    );
    assert_eq!(game.counter_count(card, CounterKind::PlusOne), 12);
    fork(&mut game, Action::PayCosts { payment: [0; 6] });
    receipt(&game, 12);
    let target = Target::Stack(game.state.stack[0].id);
    act(&mut game, Action::Pass);
    let mut counter = game.clone();
    let disallow = put(&mut counter, Q, "Disallow", Zone::Hand);
    cast(&mut counter, disallow, Some(target));
    settle(&mut counter);
    assert_eq!(counter.counter_count(card, CounterKind::PlusOne), 0);
    assert!(counter.state.turn_schedule.is_none());

    let copy = put(&mut game, Q, "Opt", Zone::Hand);
    cast(&mut game, copy, Some(target));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    receipt(&game, 12);
    game.move_object(card, Zone::Graveyard);
    settle(&mut game);
    let pending = game.observe(P).turn_schedule.unwrap().pending;
    assert_eq!(
        pending
            .iter()
            .map(|t| (t.player, t.count))
            .collect::<Vec<_>>(),
        vec![(Q, 2), (P, 2)]
    );
    advance(&mut game);
    assert_eq!(game.state.active, P);
    let schedule = game.observe(Q).turn_schedule.unwrap();
    assert_eq!(schedule.current.unwrap().count, 1);
    assert_eq!(schedule.pending.last().unwrap().count, 1);
    // An extra turn inserted in the middle of a run precedes its remainder.
    game.add_extra_turn(Q, true);
    advance(&mut game);
    assert_eq!(game.state.active, Q);
    assert!(game.power_up_prohibited_this_turn());
    for player in [P, Q, Q, Q] {
        advance(&mut game);
        assert_eq!(game.state.active, player);
        assert!(!game.power_up_prohibited_this_turn());
    }
    assert!(game.state.turn_schedule.is_none());
}

#[test]
fn large_extra_turn_runs_consume_unavoidable_skips_in_bulk() {
    let _scope = rules();
    let mut game = scenario(P);
    let card = spawn(&mut game, P, Card::HillGiant, Zone::Battlefield);
    game.add_counter(card, CounterKind::PlusOne, u64::MAX);
    act(&mut game, activate(card));
    settle(&mut game);
    let turns = u64::MAX / 5;
    for skips in [turns - 1, turns, turns + 1] {
        let mut branch = game.clone();
        branch.state.turn_skips = Some(Box::new([skips, 0]));
        advance(&mut branch);
        assert_eq!(branch.state.turn, 4);
        assert_eq!(branch.state.active, if skips < turns { P } else { Q });
        assert_eq!(
            branch.observe(Q).players[P.index()].turns_to_skip,
            skips.saturating_sub(turns)
        );
        assert_eq!(branch.state.turn_schedule.is_some(), skips < turns);
    }
    put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    advance(&mut game);
    assert_eq!(game.state.active, Q);
    assert_eq!(game.state.turn, 4);
    assert!(game.state.turn_schedule.is_none());
}

#[test]
fn competing_replacements_consume_only_one_turn_per_decision() {
    let _scope = rules();
    let mut game = scenario(P);
    put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let card = spawn(&mut game, P, Card::HillGiant, Zone::Battlefield);
    game.add_counter(card, CounterKind::PlusOne, 17);
    act(&mut game, activate(card));
    settle(&mut game);
    game.state.turn_skips = Some(Box::new([1, 0]));
    advance(&mut game);
    for remaining in [3, 2, 1] {
        assert_eq!(game.state.pending, Pending::SpendTurnSkip { player: P });
        assert_eq!(
            game.observe(Q).turn_schedule.unwrap().pending[0].count,
            remaining
        );
        reject(&mut game, Action::Pass);
        let mut spend = game.clone();
        fork(&mut spend, Action::ChooseOptional { accept: true });
        assert!(spend.state.turn_schedule.is_none());
        assert!(spend.state.turn_skips.is_none());
        assert_eq!(spend.state.active, Q);
        fork(&mut game, Action::ChooseOptional { accept: false });
    }
    assert_eq!(game.state.active, Q);
    assert_eq!(game.state.turn, 4);
    assert!(game.state.turn_schedule.is_none());
    assert_eq!(game.observe(P).players[P.index()].turns_to_skip, 1);
}
