pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBecomesBlocked,
        &[Instruction::grow(Subject::Source, 2, 2)],
    )],
    ..CardRules::EMPTY
};
