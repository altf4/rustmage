pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::RemoveControlledCreatureCounters(CounterKind::PlusOne),
            Instruction::PutCountersScaled {
                subject: Subject::Source,
                kind: CounterKind::PlusOne,
                amount: AmountValue::Multiple {
                    value: &AmountValue::ResolutionRemovedCounters,
                    factor: 2,
                },
            },
        ],
    }],
    ..CardRules::EMPTY
};
