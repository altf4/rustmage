pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            event: &TriggerCondition::YOUR_END_STEP,
            guard: StepGuard::SourceEquippedOnBattlefield,
        },
        &[Instruction::TransformSource],
    )],
    extras: &CardExtras::TRANSFORMING,
    ..CardRules::EMPTY
};
