use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    const SOURCE: CardRules = CardRules {
        enters: InitialCounters {
            plus_one: 3,
            ..CardRules::EMPTY.enters
        },
        activated: &[ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Any)),
            ..ability(&[
                Instruction::ActivationXWithSourceCounters {
                    kind: CounterKind::PlusOne,
                },
                Instruction::DamageScaled(AmountValue::ChosenX),
            ])
        }],
        ..opener(2, 2)
    };
    let mut t = Deal::new(&["Bear Cub"])
        .rules("Bear Cub", &SOURCE)
        .start(audit);
    t.announce_ability("Bear Cub", 0);
    t.raw(Action::ChooseX { value: 2 }, Action::ChooseX { value: 4 });
    t.act(Action::ChooseX { value: 1 });
    t.act(Action::ChooseTarget {
        target: Target::Player(P1),
    });
    t.finish_payment();
    t.pass();
}
