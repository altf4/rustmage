// Typed rules from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FIRST_STRIKE.union(Keywords::LIFELINK),
    extras: &CardExtras::TRANSFORMING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            event: &TriggerCondition::EACH_END_STEP,
            guard: StepGuard::at_least(StatValue::LifeGainedThisTurn, 3),
        },
        &[Instruction::TransformSource],
    )],
    ..CardRules::EMPTY
};
