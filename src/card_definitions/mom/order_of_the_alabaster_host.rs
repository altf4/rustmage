pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBecomesBlockedByCreature,
        &[Instruction::grow(Subject::Entering, -1, -1)],
    )],
    ..CardRules::EMPTY
};
