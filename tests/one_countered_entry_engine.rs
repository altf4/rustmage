//! Counter-qualified entry and a live bonus of a specific counter kind.
use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ControlledCreaturesWithCounterBonus {
            kind: CounterKind::Charge,
            stats: Stats {
                power: 1,
                toughness: 1,
            },
        }],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::FilteredEntersYou(EntryPredicate::CreatureWithCounter(
            CounterKind::Charge,
        )),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::IfSubjectHasCounter {
                subject: Subject::Entering,
                kind: CounterKind::Charge,
                skip: 1,
            },
            Instruction::PutCounters {
                subject: Subject::Entering,
                kind: CounterKind::Charge,
                amount: 1,
            },
        ],
    }],
    ..CardRules::EMPTY
};
const ENTRANT: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::FixedCounters(&[(CounterKind::Charge, 1)]),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const REMOVE_COUNTERS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        &[Instruction::RemoveAllCounters],
    ),
    ..CardRules::EMPTY
};

#[test]
fn countered_entry_trigger_checks_the_exact_creature_at_both_boundaries() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &OBSERVER),
        (Card::HillGiant, &ENTRANT),
        (Card::Shock, &REMOVE_COUNTERS),
    ]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let plain = put(&mut game, player, "Bear Cub", Zone::Hand);
        cast(&mut game, plain, None);
        settle(&mut game);
        assert_eq!(game.counter_count(plain, CounterKind::Charge), 0);
        assert_eq!(stats(&game, plain), (2, 2));

        let entrant = put(&mut game, player, "Hill Giant", Zone::Hand);
        cast(&mut game, entrant, None);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.counter_count(entrant, CounterKind::Charge), 1);
        assert_eq!(stats(&game, entrant), (3, 3));
        assert_eq!(game.state.stack.len(), 1);

        let mut removed = game.clone();
        let shock = put(&mut removed, player, "Shock", Zone::Hand);
        cast(&mut removed, shock, Some(Target::Card(entrant)));
        settle(&mut removed);
        assert_eq!(removed.counter_count(entrant, CounterKind::Charge), 0);
        assert_eq!(stats(&removed, entrant), (2, 2));

        settle(&mut game);
        assert_eq!(game.counter_count(entrant, CounterKind::Charge), 2);
        assert_eq!(stats(&game, entrant), (3, 3));
    }
}
