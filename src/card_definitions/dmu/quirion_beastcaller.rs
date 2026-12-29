pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Creature,
                ordinal: None,
            },
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        ),
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: TargetPlan::up_to(usize::MAX, TargetRule::YOUR_CREATURE),
            program: &[Instruction::DistributeCounters {
                total: AmountValue::SourceCounterQuantity(CounterKind::PlusOne),
                kind: CounterKind::PlusOne,
            }],
        },
    ],
    ..CardRules::EMPTY
};
