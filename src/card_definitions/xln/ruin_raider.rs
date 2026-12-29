pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::Attacked,
            event: &TriggerCondition::YOUR_END_STEP,
        },
        &[Instruction::RevealTopToHandLoseManaValue(
            PlayerSet::Controller,
        )],
    )],
    ..CardRules::EMPTY
};
