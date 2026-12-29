pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::CollectEvidence(3),
                    filter: SacrificeFilter::ANY,
                }),
                ..ActivationCost::TAP
            },
            &[
                Instruction::AddMana(ManaProduction::any_color(1)),
                Instruction::put_counters(Subject::Source, CounterKind::Unlock, 1),
            ],
        ),
        ActivatedAbility {
            guard: ActivationGuard::SourceCounterAtLeast {
                kind: CounterKind::Unlock,
                minimum: 5,
            },
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    sacrifice: true,
                    ..ActivationCost::ZERO
                },
                &[Instruction::surveil(3), Instruction::draw(3)],
            )
        },
    ],
    ..CardRules::EMPTY
};
