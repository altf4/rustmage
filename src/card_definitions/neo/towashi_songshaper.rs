pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_OTHER_ARTIFACT_ENTERS,
        &[Instruction::grow(Subject::Source, 1, 0)],
    )],
    ..CardRules::EMPTY
};
