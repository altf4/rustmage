pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LANDFALL,
        &[Instruction::grow(Subject::Source, 2, 2)],
    )],
    keywords: Keywords::CANT_BLOCK,
    ..CardRules::EMPTY
};
