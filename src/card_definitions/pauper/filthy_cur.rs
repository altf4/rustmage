pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDamaged,
        targets: TargetPlan::NONE,
        program: &[Instruction::LoseLifeScaled(
            PlayerSet::Controller,
            AmountValue::DamageReceivedAmount,
        )],
    }],
    ..CardRules::EMPTY
};
