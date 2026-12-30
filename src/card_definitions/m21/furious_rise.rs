pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(
                StatValue::ControlledCreaturePowerAtLeast {
                    minimum: 4,
                    other: false,
                },
                1,
            ),
            event: &TriggerCondition::YOUR_END_STEP,
        },
        &[Instruction::exile_for_play(
            AmountValue::Fixed(1),
            ExileWindow::UntilSourceExilesAnother,
        )],
    )],
    ..CardRules::EMPTY
};
