pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LANDFALL,
        &[Instruction::grow(Subject::Source, 2, 0)],
    )],
    keywords: Keywords::REACH,
    ..CardRules::EMPTY
};
