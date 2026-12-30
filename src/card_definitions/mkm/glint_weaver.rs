pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::REACH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::between(1, 3, TargetRule::CREATURE),
        program: &[
            Instruction::DistributeCounters {
                total: AmountValue::Fixed(3),
                kind: CounterKind::PlusOne,
            },
            Instruction::GainLife(
                PlayerSet::Controller,
                AmountValue::GreatestCreatureToughness,
            ),
        ],
    }],
    ..CardRules::EMPTY
};
