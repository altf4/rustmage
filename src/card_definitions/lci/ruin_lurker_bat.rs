// Direct typed behavior from the paired Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING.union(Keywords::LIFELINK),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(StatValue::DescendedThisTurn, 1),
            event: &TriggerCondition::YOUR_END_STEP,
        },
        &[Instruction::scry(1)],
    )],
    ..CardRules::EMPTY
};
