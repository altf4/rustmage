pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfEnters,
            guard: StepGuard::at_least(
                StatValue::Count(CountFilter {
                    subtype: Some("Gate"),
                    ..CountFilter::controlled(0)
                }),
                2,
            ),
        },
        &[Instruction::create_tokens(Card(16001), 1)],
    )],
    ..CardRules::EMPTY
};
