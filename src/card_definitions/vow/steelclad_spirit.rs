pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::DEFENDER,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_ENCHANTMENT_ENTERS,
        &[Instruction::AttackWithoutDefenderThisTurn],
    )],
    ..CardRules::EMPTY
};
