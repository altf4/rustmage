pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::AnyOf(&[CastFilter::InstantSorcery, CastFilter::Subtype("Wizard")]),
            ordinal: None,
        },
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::Charge,
            1,
        )],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(2))
        },
        one(TargetRule::CREATURE),
        &[
            Instruction::AllSourceCounterCost {
                kind: CounterKind::Charge,
            },
            Instruction::damage_amount(AmountValue::PaidSourceCounterQuantity(CounterKind::Charge)),
        ],
    )],
    ..CardRules::EMPTY
};
