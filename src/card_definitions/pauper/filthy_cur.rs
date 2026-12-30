pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfDamaged,
        &[Instruction::LoseLife(
            PlayerSet::Controller,
            AmountValue::DamageReceivedAmount,
        )],
    )],
    ..CardRules::EMPTY
};
