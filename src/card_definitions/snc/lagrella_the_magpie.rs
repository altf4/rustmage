pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::up_to(
                2,
                TargetRule::Grouped {
                    base: &TargetRule::OTHER_CREATURE,
                    constraint: TargetGroupConstraint::DifferentControllers,
                },
            ),
            program: &[Instruction::ExileUntilSourceLeaves(
                ExileFollowUp::ReturnTrigger(1),
            )],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::DelayedTargetEvent,
            &[Instruction::put_counters(
                Subject::Event,
                CounterKind::PlusOne,
                2,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
