pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfDamaged,
        &[Instruction::DamagePlayers(
            PlayerSet::Controller,
            AmountValue::DamageReceivedAmount,
        )],
    )],
    ..CardRules::EMPTY
};
