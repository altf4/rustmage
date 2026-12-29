pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LANDFALL,
        &[Instruction::grow(Subject::Source, 1, 0)],
    )],
    keywords: Keywords::TRAMPLE,
    ..CardRules::EMPTY
};
