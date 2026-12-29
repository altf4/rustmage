pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::When {
            guard: StepGuard::at_least(
                StatValue::Count(CountFilter {
                    subtype: Some("Dinosaur"),
                    ..CountFilter::controlled(0)
                }),
                1,
            ),
            event: &TriggerCondition::SelfAttacksOrBlocks,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::grow(Subject::Source, 1, 1)],
    }],
    ..CardRules::EMPTY
};
