pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Ward,
        &[Instruction::EvidenceWard(4)],
    )],
    keywords: Keywords::HASTE.union(Keywords::DEATHTOUCH),
    ..CardRules::EMPTY
};
