pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfEnters,
            guard: StepGuard::at_least(
                StatValue::Count(CountFilter {
                    subtype: Some("Spirit"),
                    other: true,
                    ..CountFilter::controlled(0)
                }),
                1,
            ),
        },
        &[Instruction::gain_life(3)],
    )],
    ..CardRules::EMPTY
};
