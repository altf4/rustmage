pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                generic: 0,
                colored: [1, 0, 0, 0, 0, 0],
                mana_component: true,
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                    kinds: 32,
                    ..SacrificeFilter::ANY
                })),
                ..ActivationCost::ZERO
            },
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            targets: one(object(32)),
            program: &[Instruction::Destroy],
            sorcery: false,
            cycling: false,
            exhaust: false,
            once_per_turn: false,
        },
        ActivatedAbility {
            cost: ActivationCost {
                generic: 3,
                colored: [0, 2, 0, 0, 0, 0],
                mana_component: true,
                ..ActivationCost::ZERO
            },
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            targets: one(TargetRule::SpellKinds {
                kinds: 32,
                excluded: 0,
            }),
            program: &[Instruction::Counter],
            sorcery: false,
            cycling: false,
            exhaust: false,
            once_per_turn: false,
        },
    ],
    ..CardRules::EMPTY
};
