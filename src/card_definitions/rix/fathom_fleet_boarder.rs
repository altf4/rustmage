pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::If {
                guard: StepGuard::at_most(
                    StatValue::Count(CountFilter {
                        subtype: Some("Pirate"),
                        other: true,
                        ..CountFilter::controlled(0)
                    }),
                    0,
                ),
                skip: 1,
            },
            Instruction::lose_life(2),
        ],
    }],
    ..CardRules::EMPTY
};
