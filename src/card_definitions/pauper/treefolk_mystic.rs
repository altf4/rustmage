pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBlocksOrBecomesBlockedByCreature,
        &[Instruction::DestroyAurasOnEventPermanent],
    )],
    ..CardRules::EMPTY
};
