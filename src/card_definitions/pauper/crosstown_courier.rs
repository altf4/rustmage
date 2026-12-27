pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SourceCombatDamageToPlayer,
        targets: TargetPlan::NONE,
        program: &[Instruction::Mill(
            PlayerSet::DamagedPlayer,
            MillAmount::Amount(AmountValue::DamageEventAmount),
        )],
    }],
    ..CardRules::EMPTY
};
