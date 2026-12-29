pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(1))
            },
            &[
                Instruction::gain_life(1),
                Instruction::put_counters(Subject::Source, CounterKind::Brick, 1),
            ],
        ),
        ActivatedAbility {
            guard: ActivationGuard::SourceCounterAtLeast {
                kind: CounterKind::Brick,
                minimum: 3,
            },
            ..ActivatedAbility::tap(&[Instruction::gain_life(2)])
        },
    ],
    ..CardRules::EMPTY
};
