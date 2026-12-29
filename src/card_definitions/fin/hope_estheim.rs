pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::LIFELINK,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_END_STEP,
        targets: TargetPlan::NONE,
        program: &[Instruction::Mill(
            PlayerSet::Opponent,
            MillAmount::Amount(AmountValue::LifeGainedThisTurn),
        )],
    }],
    ..CardRules::EMPTY
};
