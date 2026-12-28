pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Single(TargetSpec {
            rule: TargetRule::Creature,
            min: 1,
            max: 3,
        }),
        program: &[Instruction::DistributeCounters {
            total: AmountValue::Fixed(3),
            kind: CounterKind::PlusOne,
        }],
    }],
    ..CardRules::EMPTY
};
