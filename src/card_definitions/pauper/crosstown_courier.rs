pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        &[Instruction::Mill(
            PlayerSet::DamagedPlayer,
            MillAmount::Amount(AmountValue::DamageEventAmount),
        )],
    )],
    ..CardRules::EMPTY
};
