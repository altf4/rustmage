pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::LIFELINK,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_END_STEP,
        &[Instruction::Mill(
            PlayerSet::Opponent,
            MillAmount::Amount(AmountValue::LifeGainedThisTurn),
        )],
    )],
    ..CardRules::EMPTY
};
