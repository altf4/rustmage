pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::between(1, 3, TargetRule::CREATURE),
        program: &[Instruction::DistributeCounters {
            total: AmountValue::Fixed(3),
            kind: CounterKind::PlusOne,
        }],
    }],
    ..CardRules::EMPTY
};
