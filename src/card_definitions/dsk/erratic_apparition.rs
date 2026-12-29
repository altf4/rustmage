pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::FLYING.union(Keywords::VIGILANCE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Eerie,
        &[Instruction::grow(Subject::Source, 1, 1)],
    )],
    ..CardRules::EMPTY
};
