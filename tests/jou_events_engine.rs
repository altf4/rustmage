//! Independent counter occurrences and source-bound rule events.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules, one},
        *,
    },
    engine::*,
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn branch(game: &mut Game, action: Action) {
    let saved = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    let mut child = game.clone();
    child
        .apply_index(game.actor().unwrap(), game.revision(), index)
        .unwrap();
    act(game, action);
    assert_eq!(game.snapshot(), child.snapshot());
    child.restore(&saved).unwrap();
    assert_eq!(child.snapshot(), saved);
}

const INDIVIDUAL: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::PlusOne, 2)],
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEachCounterAdded(CounterKind::PlusOne),
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[Instruction::RemoveCountersOfKind {
            subject: Subject::Targets,
            kind: CounterKind::PlusOne,
            amount: AmountValue::Fixed(1),
        }],
    }],
    ..CardRules::EMPTY
};

fn choose_both(game: &mut Game, first: CardId, second: CardId) {
    assert_eq!(game.state.ordering_triggers.len(), 2);
    choose(game, |a| matches!(a, Action::PutTrigger { .. }));
    for id in [first, second] {
        branch(
            game,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(game, Action::FinishTargets);
        }
    }
    assert_eq!(game.state.stack.len(), 2);
    settle(game);
}

#[test]
fn each_committed_counter_gets_its_own_target_on_entry_and_after_doubling() {
    let _rules = fixture_rules::activate(&[(named("Grizzly Bears"), &INDIVIDUAL)]);
    for p in [Player::P0, Player::P1] {
        let mut game = scenario(p);
        let [a, b] =
            ["Bear Cub", "Hill Giant"].map(|n| put(&mut game, p.other(), n, Zone::Battlefield));
        for id in [a, b] {
            game.add_counter(id, CounterKind::PlusOne, 1);
        }
        let source = put(&mut game, p, "Grizzly Bears", Zone::Hand);
        cast(&mut game, source, None);
        passes(&mut game);
        choose_both(&mut game, a, b);
        for id in [a, b] {
            assert_eq!(game.counter_count(id, CounterKind::PlusOne), 0);
        }

        let mut prevented = game.clone();
        put(&mut prevented, p.other(), "Solemnity", Zone::Battlefield);
        let spell = put(&mut prevented, p, "Basri's Solidarity", Zone::Hand);
        cast(&mut prevented, spell, None);
        settle(&mut prevented);
        assert_eq!(prevented.counter_count(source, CounterKind::PlusOne), 2);

        put(&mut game, p, "Doubling Season", Zone::Battlefield);
        let spell = put(&mut game, p, "Basri's Solidarity", Zone::Hand);
        cast(&mut game, spell, None);
        passes(&mut game);
        // An opposing creature is a legal target even if it has no counter.
        choose_both(&mut game, a, a);
        assert_eq!(game.counter_count(source, CounterKind::PlusOne), 4);
    }
}

const SCRY_WATCHER: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Scried,
        &[Instruction::gain_life(1)],
    )],
    ..CardRules::EMPTY
};

const ARRANGE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::scry(0),
            Instruction::surveil(1),
            Instruction::scry(3),
            Instruction::scry(1),
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn scry_triggers_once_per_positive_instruction_even_when_nothing_goes_to_bottom() {
    let _rules = fixture_rules::activate(&[
        (named("Opt"), &ARRANGE),
        (named("Doubling Season"), &SCRY_WATCHER),
    ]);
    let p = Player::P1;
    let mut game = scenario(p);
    for owner in [p, p.other()] {
        put(&mut game, owner, "Doubling Season", Zone::Battlefield);
    }
    let spell = put(&mut game, p, "Opt", Zone::Hand);
    cast(&mut game, spell, None);
    passes(&mut game);
    for _ in 0..5 {
        assert_eq!(game.actor(), Some(p));
        assert!(game.observe(p.other()).known_library_top[p.index()].is_none());
        choose(&mut game, |a| {
            matches!(
                a,
                Action::ArrangeLibrary {
                    destination: LibraryDestination::Top,
                    ..
                }
            )
        });
    }
    assert_eq!(game.state.ordering_triggers.len(), 2);
    choose(&mut game, |a| matches!(a, Action::PutTrigger { .. }));
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 22);
    assert_eq!(game.state.players[p.other().index()].life, 20);
}
