pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    activated: &[
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Union(&[
                TargetRule::Player {
                    opponent_only: false,
                },
                object(PLANESWALKER_KIND as u8),
            ])),
            program: &[Instruction::Damage(1)],
            once_per_turn: false,
            sorcery: false,
            cycling: false,
            exhaust: false,
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Creature),
            program: &[Instruction::ExertCost, Instruction::Damage(1)],
            once_per_turn: false,
            sorcery: false,
            cycling: false,
            exhaust: false,
        },
    ],
    ..CardRules::EMPTY
};
