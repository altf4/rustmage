pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    keywords: Keywords::DEFENDER,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfCombatDamaged,
        &[Instruction::GainLife(
            PlayerSet::Controller,
            AmountValue::DamageReceivedAmount,
        )],
    )],
    ..CardRules::EMPTY
};
