pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::put_group_counters(
                BattlefieldGroup::OPPOSING_CREATURES,
                CounterKind::Rejection,
                1,
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::End,
                relation: CastRelation::You,
                guard: StepGuard::Always,
            },
            targets: TargetPlan::up_to(
                1,
                TargetRule::Filtered {
                    base: &TargetRule::OPPOSING_CREATURE,
                    predicate: &TargetPredicate::HasCounter(CounterKind::Rejection),
                },
            ),
            program: &[Instruction::OwnerLibrary],
        },
    ],
    ..CardRules::EMPTY
};
