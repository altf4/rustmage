pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OtherControlledCreatureAttacks,
        &[Instruction::grow(Subject::Entering, 0, 1)],
    )],
    ..CardRules::EMPTY
};
