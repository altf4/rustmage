pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 7),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBecomesBlockedByCreature,
        &[Instruction::ExileEventPermanentUntilSourceLeaves],
    )],
    ..CardRules::EMPTY
};
