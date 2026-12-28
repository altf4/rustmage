pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDamaged,
        targets: TargetPlan::NONE,
        program: &[Instruction::DamagePlayers(
            PlayerSet::Controller,
            AmountValue::DamageReceivedAmount,
        )],
    }],
    ..CardRules::EMPTY
};
