pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfAttacks,
            guard: StepGuard::at_least(
                StatValue::Count(CountFilter {
                    subtype: Some("Warrior"),
                    other: true,
                    ..CountFilter::controlled(0)
                }),
                1,
            ),
        },
        &[Instruction::grow(Subject::Source, 1, 1)],
    )],
    ..CardRules::EMPTY
};
