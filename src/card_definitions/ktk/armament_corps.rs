pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::between(1, 2, TargetRule::YOUR_CREATURE),
        program: &[Instruction::DistributeCounters {
            total: AmountValue::Fixed(2),
            kind: CounterKind::PlusOne,
        }],
    }],
    ..CardRules::EMPTY
};
