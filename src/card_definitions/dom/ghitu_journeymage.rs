pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(
                StatValue::Count(CountFilter {
                    subtype: Some("Wizard"),
                    other: true,
                    ..CountFilter::controlled(0)
                }),
                1,
            ),
            event: &TriggerCondition::SelfEnters,
        },
        &[Instruction::damage_players(PlayerSet::Opponent, 2)],
    )],
    ..CardRules::EMPTY
};
