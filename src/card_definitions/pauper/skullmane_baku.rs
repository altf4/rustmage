pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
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
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(1))
        },
        one(TargetRule::CREATURE),
        &[
            Instruction::SourceCounterCost {
                kind: CounterKind::Ki,
            },
            Instruction::Grow {
                subject: Subject::Targets,
                power: -1,
                toughness: -1,
                amount: AmountValue::PaidSourceCounterQuantity(CounterKind::Ki),
            },
        ],
    )],
    ..CardRules::EMPTY
};
