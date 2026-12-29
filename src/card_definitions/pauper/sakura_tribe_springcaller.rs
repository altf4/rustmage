pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[Instruction::AddRetainedManaScaled {
            color: 4,
            amount: AmountValue::Fixed(1),
            retention: ManaRetention::Turn,
        }],
    )],
    ..CardRules::EMPTY
};
