pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(
                StatValue::Count(CountFilter {
                    subtype: Some("Elf"),
                    other: true,
                    ..CountFilter::controlled(0)
                }),
                1,
            ),
            event: &TriggerCondition::SelfEnters,
        },
        &[Instruction::create_tokens(Card(5310), 1)],
    )],
    ..CardRules::EMPTY
};
