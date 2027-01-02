pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::INDESTRUCTIBLE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfAttacksWithAtLeastOtherCreatures(2),
        &[Instruction::grow(Subject::Source, 5, 5)],
    )],
    ..CardRules::EMPTY
};
