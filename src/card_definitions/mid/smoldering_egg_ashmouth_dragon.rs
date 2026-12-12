pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    keywords: Keywords::DEFENDER,
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ManaSpent {
            minimum: 0,
            increment: false,
            event: &TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::InstantSorcery,
                ordinal: None,
            },
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::PutCountersScaled {
                subject: Subject::Source,
                kind: CounterKind::Ember,
                amount: AmountValue::ManaSpent,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::SourceCounterQuantity(CounterKind::Ember),
                minimum: 7,
                skip: 2,
            },
            Instruction::RemoveAllSourceCounters(CounterKind::Ember),
            Instruction::TransformSource,
        ],
    }],
    ..CardRules::EMPTY
};
