pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING
        .union(Keywords::TRAMPLE)
        .union(Keywords::HASTE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::EACH_END_STEP,
        &[Instruction::ShuffleSourceIntoOwnerLibrary],
    )],
    ..CardRules::EMPTY
};
