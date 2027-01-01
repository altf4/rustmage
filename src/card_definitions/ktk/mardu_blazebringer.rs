pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfAttacksOrBlocks,
        &[Instruction::SacrificeSourceAtEndCombat],
    )],
    ..CardRules::EMPTY
};
