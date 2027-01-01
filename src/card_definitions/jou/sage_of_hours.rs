pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Targeted {
                filter: &CastFilter::Any,
                target: CastTarget::Source,
            },
            ordinal: None,
        },
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::PlusOne,
            1,
        )],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::ZERO,
        TargetPlan::NONE,
        &[
            Instruction::AllSourceCounterCost {
                kind: CounterKind::PlusOne,
            },
            Instruction::ExtraTurns(AmountValue::Divided {
                value: &AmountValue::PaidSourceCounterQuantity(CounterKind::PlusOne),
                divisor: std::num::NonZeroU16::new(5).unwrap(),
            }),
        ],
    )],
    ..CardRules::EMPTY
};
