pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Any),
            program: &[Instruction::PreventNextDamageToTarget {
                amount: AmountValue::Fixed(1),
            }],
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
            targets: one(TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: &TargetPredicate::Legendary,
            }),
            program: &[Instruction::PreventDamageToTargetsThisTurn],
            once_per_turn: false,
            sorcery: false,
            cycling: false,
            exhaust: false,
        },
    ],
    ..CardRules::EMPTY
};
