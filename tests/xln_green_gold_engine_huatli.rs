//! Divided loyalty damage remembers only actual creature recipients.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const HUATLI: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            loyalty: Some(0),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Single(TargetSpec {
            rule: TargetRule::CREATURE,
            min: 0,
            max: usize::MAX,
        }),
        program: &[
            Instruction::SourceCounterCost {
                kind: CounterKind::Loyalty,
            },
            Instruction::DamageDivided {
                total: AmountValue::ChosenX,
                remember_creatures: true,
            },
            Instruction::PreventDamagedCreaturesBlockingThisTurn,
        ],
        cycling: false,
        sorcery: true,
        once_per_turn: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};

fn announce(game: &mut Game, card: CardId) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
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
fn divided_x_loyalty_damage_locks_only_creatures_actually_damaged() {
    let definition = Card::from_name("Sorin, Vampire Lord").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &HUATLI)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let walker = spawn(&mut game, player, definition, Zone::Hand);
    let dovin = put(&mut game, player, "Dovin, Hand of Control", Zone::Hand);
    let attack = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let first = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let protected = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let untouched = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    cast(&mut game, walker, None);
    settle(&mut game);
    cast(&mut game, dovin, None);
    settle(&mut game);
    announce(&mut game, dovin);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(protected),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay_if_due(&mut game);
    settle(&mut game);

    announce(&mut game, walker);
    let mut zero = game.clone();
    act(&mut zero, Action::ChooseSourceCounterAmount { amount: 0 });
    if zero.legal_actions().contains(&Action::FinishTargets) {
        act(&mut zero, Action::FinishTargets);
    }
    pay_if_due(&mut zero);
    settle(&mut zero);
    assert_eq!(zero.counter_count(walker, CounterKind::Loyalty), 3);
    assert_eq!(zero.object_view(first).damage, 0);

    act(&mut game, Action::ChooseSourceCounterAmount { amount: 3 });
    for card in [first, protected] {
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    act(&mut game, Action::FinishTargets);
    reject(&mut game, Action::AllocateTargetAmount { amount: 0 });
    act(&mut game, Action::AllocateTargetAmount { amount: 2 });
    act(&mut game, Action::AllocateTargetAmount { amount: 1 });
    pay_if_due(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(walker).zone, Zone::Graveyard);
    assert_eq!(game.object_view(first).damage, 2);
    assert_eq!(game.object_view(protected).damage, 0);

    game.state.objects[attack as usize].summoning_sick = false;
    game.begin_step(Step::BeginCombat);
    game.give_priority();
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Attack { card: attack });
    act(&mut game, Action::FinishAttackers);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.state.pending, Pending::Blockers);
    reject(
        &mut game,
        Action::Block {
            blocker: first,
            attacker: attack,
        },
    );
    assert!(game.legal_actions().contains(&Action::Block {
        blocker: protected,
        attacker: attack
    }));
    assert!(game.legal_actions().contains(&Action::Block {
        blocker: untouched,
        attacker: attack
    }));
}

#[test]
fn wide_divided_loyalty_checks_exact_membership_once_per_target_and_hit() {
    let definition = Card::from_name("Sorin, Vampire Lord").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &HUATLI)]);
    let player = Player::P0;
    for width in [8, 64] {
        let mut game = scenario(player);
        let walker = spawn(&mut game, player, definition, Zone::Hand);
        cast(&mut game, walker, None);
        settle(&mut game);
        game.add_counter(walker, CounterKind::Loyalty, (width - 3) as u64);
        let targets: Vec<_> = (0..width)
            .map(|_| put(&mut game, player.other(), "Hill Giant", Zone::Battlefield))
            .collect();
        let untouched = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
        let source = game.object_ref(walker);

        announce(&mut game, walker);
        act(
            &mut game,
            Action::ChooseSourceCounterAmount {
                amount: width as u64,
            },
        );
        for &card in targets.iter().rev() {
            act(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(card),
                },
            );
        }
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        for _ in 0..width {
            act(&mut game, Action::AllocateTargetAmount { amount: 1 });
        }
        pay_if_due(&mut game);
        let declared: Vec<_> = game
            .state
            .stack
            .last()
            .unwrap()
            .target_allocations
            .as_ref()
            .unwrap()
            .iter()
            .map(|row| row.target.object.unwrap())
            .collect();
        assert_eq!(declared.len(), width);
        Game::take_damage_membership_rows();
        settle(&mut game);
        let work = Game::take_damage_membership_rows();
        assert_eq!(game.object_view(walker).zone, Zone::Graveyard);
        assert_eq!(game.object_view(untouched).damage, 0);
        for &card in &targets {
            assert_eq!(game.object_view(card).damage, 1);
        }
        let locked: Vec<_> = game
            .observe(player)
            .keyword_effects
            .into_iter()
            .filter(|row| {
                row.origin == (KeywordEffectOrigin::Resolution { source })
                    && row.keywords == Keywords::NONE
                    && row.rules == Keywords::CANT_BLOCK
            })
            .map(|row| row.recipient)
            .collect();
        assert_eq!(locked, declared);
        assert_eq!(
            work,
            (width * 2, width),
            "bounded membership work at width {width}"
        );
    }
}
