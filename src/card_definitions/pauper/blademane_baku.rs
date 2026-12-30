pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::AnyOf(&[
                CastFilter::Subtype("Spirit"),
                CastFilter::Subtype("Arcane"),
            ]),
            ordinal: None,
        },
        &[
            Instruction::may(1),
            Instruction::put_counters(Subject::Source, CounterKind::Ki, 1),
        ],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(1)),
        &[
            Instruction::SourceCounterCost {
                kind: CounterKind::Ki,
            },
            Instruction::Grow {
                subject: Subject::Source,
                power: 2,
                toughness: 0,
                amount: AmountValue::PaidSourceCounterQuantity(CounterKind::Ki),
            },
        ],
    )],
    ..CardRules::EMPTY
};
