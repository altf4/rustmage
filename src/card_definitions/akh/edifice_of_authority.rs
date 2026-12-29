pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(1))
            },
            one(TargetRule::CREATURE),
            &[
                Instruction::PreventTargetAttackThisTurn,
                Instruction::put_counters(Subject::Source, CounterKind::Brick, 1),
            ],
        ),
        ActivatedAbility {
            guard: ActivationGuard::SourceCounterAtLeast {
                kind: CounterKind::Brick,
                minimum: 3,
            },
            ..ActivatedAbility::battlefield(
                ActivationCost {
                    tap: true,
                    ..ActivationCost::mana(generic(1))
                },
                one(TargetRule::CREATURE),
                &[
                    Instruction::PreventTargetAttackAndBlockUntilNextTurn,
                    Instruction::PreventTargetActivationsUntilNextTurn,
                ],
            )
        },
    ],
    ..CardRules::EMPTY
};
