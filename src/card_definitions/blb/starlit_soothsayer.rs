pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::GainedOrLostLife,
            event: &TriggerCondition::YOUR_END_STEP,
        },
        &[Instruction::surveil(1)],
    )],
    ..CardRules::EMPTY
};
