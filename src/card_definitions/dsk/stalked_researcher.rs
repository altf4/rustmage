pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::DEFENDER,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Eerie,
        &[Instruction::AttackWithoutDefenderThisTurn],
    )],
    ..CardRules::EMPTY
};
