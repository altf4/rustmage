const TAP: ActivatedAbility = ActivatedAbility::tap(&[Instruction::put_counters(
    Subject::Source,
    CounterKind::Oil,
    1,
)]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        TAP,
        ActivatedAbility::untargeted(
            ActivationCost::TAP.with_self_sacrifice(),
            &[Instruction::DestroyManaValueExactly {
                kinds: u16::MAX,
                excluded: LAND_KIND,
                amount: AmountValue::SourceCounterQuantity(CounterKind::Oil),
            }],
        ),
        ActivatedAbility::battlefield(
            ActivationCost {
                sacrifice: true,
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::RemovePermanentCounters {
                        amount: printed_nonzero!(10),
                        kind: CounterKind::Oil,
                        bearer_kinds: 0,
                    },
                    filter: SacrificeFilter::ANY,
                }),
                ..ActivationCost::TAP
            },
            one(TargetRule::Any),
            &[Instruction::damage(10)],
        ),
    ],
    ..CardRules::EMPTY
};
