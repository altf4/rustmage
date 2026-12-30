pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::ControlsCreatureWithPowerAboveBase,
            event: &TriggerCondition::YOUR_END_STEP,
        },
        &[Instruction::create_tokens(Card::from_catalogue_id(5318), 1)],
    )],
    ..CardRules::EMPTY
};
