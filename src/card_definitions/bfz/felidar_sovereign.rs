pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 6),
    keywords: Keywords::VIGILANCE.union(Keywords::LIFELINK),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(StatValue::ControllerLife, 40),
            event: &TriggerCondition::YOUR_UPKEEP,
        },
        &[Instruction::WinGame],
    )],
    ..CardRules::EMPTY
};
