pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::Single(TargetSpec {
                min: 0,
                max: 2,
                rule: TargetRule::Grouped {
                    base: &TargetRule::Filtered {
                        base: &TargetRule::Creature,
                        predicate: &TargetPredicate::OtherThanSource,
                    },
                    constraint: TargetGroupConstraint::DifferentControllers,
                },
            }),
            program: &[Instruction::ExileUntilSourceLeavesWithReturnTrigger { ability: 1 }],
        },
        TriggeredAbility {
            condition: TriggerCondition::DelayedTargetEvent,
            targets: TargetPlan::NONE,
            program: &[Instruction::PutCountersOnEventPermanent {
                kind: CounterKind::PlusOne,
                amount: 2,
            }],
        },
    ],
    ..CardRules::EMPTY
};
