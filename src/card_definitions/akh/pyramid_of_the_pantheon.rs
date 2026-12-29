pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(2))
            },
            &[
                Instruction::AddMana(ManaProduction::any_color(1)),
                Instruction::put_counters(Subject::Source, CounterKind::Brick, 1),
            ],
        ),
        ActivatedAbility {
            guard: ActivationGuard::SourceCounterAtLeast {
                kind: CounterKind::Brick,
                minimum: 3,
            },
            ..ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::any_color(3))])
        },
    ],
    ..CardRules::EMPTY
};
