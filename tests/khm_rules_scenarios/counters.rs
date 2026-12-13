use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const HALF: ReplacementSpec = ReplacementSpec::HalveCountersPlacedByOpponents;
const DOUBLE: ReplacementSpec = ReplacementSpec::DoubleCountersPlacedByController {
    condition: StatValue::Fixed(1),
};
const PLUS: ReplacementSpec = ReplacementSpec::Counters {
    filter: ReplacementFilter::Permanent,
    kind: None,
    factor: 1,
    add: 1,
    effects_only: false,
};
const PRAETOR: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::Replacement(0, DOUBLE)],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::Replacement(1, HALF)],
        },
    ],
    extras: &CardExtras {
        replacement_effects: &[DOUBLE, HALF],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const INCREMENT: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, PLUS)],
    }],
    extras: &CardExtras {
        replacement_effects: &[PLUS],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const MIXED: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Creature,
            min: 2,
            max: 2,
        }),
        &[Instruction::PutCountersMixed {
            subject: Subject::Targets,
            amounts: &[
                (CounterKind::PlusOne, 3),
                (CounterKind::Charge, 1),
                (CounterKind::Shield, 4),
                (CounterKind::Stun, 0),
            ],
        }],
    ),
    ..CardRules::EMPTY
};
const PLAYER_COUNTERS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::PutPlayerCountersScaled {
                players: PlayerSet::Each,
                kind: PlayerCounterKind::Energy,
                amount: AmountValue::Fixed(3),
            },
            Instruction::PutPlayerCountersScaled {
                players: PlayerSet::Each,
                kind: PlayerCounterKind::Poison,
                amount: AmountValue::Fixed(1),
            },
        ],
    ),
    ..CardRules::EMPTY
};
const WALKER: CardRules = CardRules {
    effect: Effect::Permanent,
    enters: InitialCounters {
        loyalty: 5,
        ..CardRules::EMPTY.enters
    },
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        sorcery: true,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        cost: ActivationCost {
            loyalty: Some(1),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 2)],
    }],
    ..CardRules::EMPTY
};
fn identity(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn choose_replacement(game: &mut Game, source: CardId, ability: u16) {
    let action = Action::ChooseReplacement {
        source: game.object_ref(source),
        ability,
    };
    for _ in 0..12 {
        if game.legal_actions().contains(&action) {
            act(game, action);
            return;
        }
        assert_eq!(game.state.pending, Pending::Priority);
        act(game, Action::Pass);
    }
    panic!("replacement choice never appeared");
}
fn priority(game: &mut Game, player: Player) {
    if game.actor() != Some(player) {
        act(game, Action::Pass);
    }
    assert_eq!(game.actor(), Some(player));
}

#[test]
fn affected_controllers_independently_order_a_placers_halving_and_permanent_plus_one() {
    let provider = identity("Short Bow");
    let add = identity("Spare Dagger");
    let _rules = fixture_rules::activate(&[
        (provider, &PRAETOR),
        (add, &INCREMENT),
        (Card::Shock, &MIXED),
    ]);
    for p in [Player::P0, Player::P1] {
        let q = p.other();
        let mut game = scenario(p);
        let halve = spawn(&mut game, q, provider, Zone::Battlefield);
        let ours = spawn(&mut game, p, add, Zone::Battlefield);
        let theirs = spawn(&mut game, q, add, Zone::Battlefield);
        let a = put(&mut game, p, "Bear Cub", Zone::Battlefield);
        let b = put(&mut game, q, "Bear Cub", Zone::Battlefield);
        let spell = spawn(&mut game, p, Card::Shock, Zone::Hand);
        announce(&mut game, spell, &[Target::Card(a), Target::Card(b)]);
        for _ in 0..2 {
            act(&mut game, Action::Pass);
        }
        let action = Action::ChooseReplacement {
            source: game.object_ref(halve),
            ability: 1,
        };
        let view = game.observe(p);
        let i = view
            .actions
            .iter()
            .position(|candidate| candidate == &action)
            .unwrap();
        let checkpoint = game.snapshot();
        assert_eq!(game.apply(q, action.clone()), Err(Error::WrongActor));
        assert_eq!(game.snapshot(), checkpoint);
        let mut indexed = game.clone();
        indexed.apply_index(p, view.revision, i).unwrap();
        act(&mut game, action);
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert_eq!(game.actor(), Some(q));
        assert_eq!(game.counter_count(a, CounterKind::PlusOne), 0);
        assert_eq!(game.counter_count(b, CounterKind::Shield), 0);
        choose_replacement(&mut game, theirs, 0);
        settle(&mut game);
        for (who, expected) in [(a, [2, 0, 3, 0]), (b, [2, 1, 2, 0])] {
            assert_eq!(
                [
                    CounterKind::PlusOne,
                    CounterKind::Charge,
                    CounterKind::Shield,
                    CounterKind::Stun
                ]
                .map(|k| game.counter_count(who, k)),
                expected
            );
        }
        indexed.restore(&checkpoint).unwrap();
        choose_replacement(&mut indexed, ours, 0);
        choose_replacement(&mut indexed, halve, 1);
        settle(&mut indexed);
        assert_eq!(indexed.counter_count(a, CounterKind::Charge), 1);
        assert_eq!(indexed.counter_count(b, CounterKind::Charge), 0);
    }
}

#[test]
fn player_counters_use_the_placer_even_when_both_players_receive_the_same_event() {
    let provider = identity("Short Bow");
    let opt = identity("Opt");
    let _rules = fixture_rules::activate(&[(provider, &PRAETOR), (opt, &PLAYER_COUNTERS)]);
    for p in [Player::P0, Player::P1] {
        let mut game = scenario(p);
        spawn(&mut game, p, provider, Zone::Battlefield);
        let theirs = spawn(&mut game, p.other(), opt, Zone::Hand);
        let ours = spawn(&mut game, p, opt, Zone::Hand);
        priority(&mut game, p.other());
        cast(&mut game, theirs, None);
        settle(&mut game);
        for player in &game.state.players {
            assert_eq!(player.player_counter(PlayerCounterKind::Energy), 1);
            assert_eq!(player.player_counter(PlayerCounterKind::Poison), 0);
        }
        priority(&mut game, p);
        cast(&mut game, ours, None);
        settle(&mut game);
        for player in &game.state.players {
            assert_eq!(player.player_counter(PlayerCounterKind::Energy), 7);
            assert_eq!(player.player_counter(PlayerCounterKind::Poison), 2);
        }
    }
}

#[test]
fn halving_applies_to_entry_and_a_positive_loyalty_cost_that_becomes_zero() {
    let provider = identity("Short Bow");
    let planeswalker = identity("Kaito, Cunning Infiltrator");
    let _rules = fixture_rules::activate(&[(provider, &PRAETOR), (planeswalker, &WALKER)]);
    let p = Player::P1;
    let mut game = scenario(p);
    spawn(&mut game, p.other(), provider, Zone::Battlefield);
    let walker = spawn(&mut game, p, planeswalker, Zone::Hand);
    cast(&mut game, walker, None);
    settle(&mut game);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 2);
    let activation = Action::AnnounceActivate {
        card: walker,
        ability: 0,
        counter_payment: Counters::default(),
    };
    act(&mut game, activation.clone());
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 2);
    assert_eq!(game.state.players[p.index()].life, 22);
    reject(&mut game, activation);
}
