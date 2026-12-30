pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LANDFALL,
        &[Instruction::grow(Subject::Source, 1, 1)],
    )],
    keywords: Keywords::REACH.union(Keywords::DEATHTOUCH),
    ..CardRules::EMPTY
};
