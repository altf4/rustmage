pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::CollectEvidence(3),
                    filter: SacrificeFilter::ANY,
                }),
                ..ActivationCost::ZERO
            },
            exhaust: false,
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            cycling: false,
            sorcery: false,
            once_per_turn: false,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::AddMana(ManaProduction::Choice {
                    mask: 31,
                    amount: 1,
                }),
                Instruction::put_counters(Subject::Source, CounterKind::Unlock, 1),
            ],
        },
        ActivatedAbility {
            cost: ActivationCost {
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            exhaust: false,
            guard: ActivationGuard::SourceCounterAtLeast {
                kind: CounterKind::Unlock,
                minimum: 5,
            },
            origin: ActivationOrigin::Battlefield,
            cycling: false,
            sorcery: false,
            once_per_turn: false,
            targets: TargetPlan::NONE,
            program: &[Instruction::surveil(3), Instruction::draw(3)],
        },
    ],
    ..CardRules::EMPTY
};
