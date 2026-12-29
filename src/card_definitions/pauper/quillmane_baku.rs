pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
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
        one(TargetRule::ManaValueAtMost {
            base: &TargetRule::CREATURE,
            amount: AmountValue::PaidSourceCounterQuantity(CounterKind::Ki),
            maximum: None,
        }),
        &[
            Instruction::SourceCounterCost {
                kind: CounterKind::Ki,
            },
            Instruction::RETURN_TO_HAND,
        ],
    )],
    ..CardRules::EMPTY
};
