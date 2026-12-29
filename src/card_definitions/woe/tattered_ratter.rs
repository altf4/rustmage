pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledSubtypeBecomesBlocked("Rat"),
        &[Instruction::grow(Subject::Entering, 2, 0)],
    )],
    ..CardRules::EMPTY
};
