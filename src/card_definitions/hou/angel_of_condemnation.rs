pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING.union(Keywords::VIGILANCE),
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                generic: 2,
                colored: [1, 0, 0, 0, 0, 0],
                mana_component: true,
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::OtherThanSource,
            }),
            program: &[Instruction::BlinkUntilEndStep { under_owner: true }],
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cycling: false,
            once_per_turn: false,
            sorcery: false,
            exhaust: false,
        },
        ActivatedAbility {
            cost: ActivationCost {
                generic: 2,
                colored: [1, 0, 0, 0, 0, 0],
                mana_component: true,
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::OtherThanSource,
            }),
            program: &[
                Instruction::ExertCost,
                Instruction::ExileUntilSourceLeaves(ExileFollowUp::None),
            ],
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cycling: false,
            once_per_turn: false,
            sorcery: false,
            exhaust: false,
        },
    ],
    ..CardRules::EMPTY
};
