pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::EACH_END_STEP,
        &[Instruction::SacrificeSource],
    )],
    keywords: Keywords::HASTE.union(Keywords::TRAMPLE),
    ..CardRules::EMPTY
};
