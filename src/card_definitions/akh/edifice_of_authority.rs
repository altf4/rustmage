pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                generic: 1,
                mana_component: true,
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Creature),
            program: &[
                Instruction::PreventTargetAttackThisTurn,
                Instruction::PutCounters {
                    subject: Subject::Source,
                    kind: CounterKind::Brick,
                    amount: 1,
                },
            ],
            sorcery: false,
            cycling: false,
            once_per_turn: false,
            exhaust: false,
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::SourceCounterAtLeast {
                kind: CounterKind::Brick,
                minimum: 3,
            },
            cost: ActivationCost {
                generic: 1,
                mana_component: true,
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Creature),
            program: &[
                Instruction::PreventTargetAttackAndBlockUntilNextTurn,
                Instruction::PreventTargetActivationsUntilNextTurn,
            ],
            sorcery: false,
            cycling: false,
            once_per_turn: false,
            exhaust: false,
        },
    ],
    ..CardRules::EMPTY
};
