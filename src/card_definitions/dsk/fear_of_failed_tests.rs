pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 7),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        &[Instruction::Draw(
            PlayerSet::Controller,
            AmountValue::DamageEventAmount,
        )],
    )],
    ..CardRules::EMPTY
};
