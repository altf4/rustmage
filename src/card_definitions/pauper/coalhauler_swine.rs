pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDamaged,
        targets: TargetPlan::NONE,
        program: &[Instruction::DamagePlayers(
            PlayerSet::Each,
            AmountValue::DamageReceivedAmount,
        )],
    }],
    ..CardRules::EMPTY
};
