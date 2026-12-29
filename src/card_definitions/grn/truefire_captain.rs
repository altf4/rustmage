pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[
        TriggeredAbility::MENTOR,
        TriggeredAbility {
            condition: TriggerCondition::SelfDamaged,
            targets: one(TargetRule::PLAYER),
            program: &[Instruction::damage_amount(
                AmountValue::DamageReceivedAmount,
            )],
        },
    ],
    ..CardRules::EMPTY
};
