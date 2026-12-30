pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(4, TargetRule::YOUR_CREATURE),
        program: &[Instruction::DistributeCounters {
            total: AmountValue::Fixed(4),
            kind: CounterKind::PlusOne,
        }],
    }],
    ..CardRules::EMPTY
};
