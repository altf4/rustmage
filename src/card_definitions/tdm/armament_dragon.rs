pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Single(TargetSpec {
            rule: TargetRule::creature_you_control(),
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
