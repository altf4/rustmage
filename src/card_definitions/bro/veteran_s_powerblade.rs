pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(2, 0)],
    }],
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                generic: 0,
                colored: [1, 0, 0, 0, 0, 0],
                mana_component: true,
                tap: false,
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Filtered {
                base: &TargetRule::YOUR_CREATURE,
                predicate: &TargetPredicate::Subtype("Soldier"),
            }),
            program: &[Instruction::AttachSource],
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            cycling: false,
            sorcery: true,
            exhaust: false,
            once_per_turn: false,
        },
        ActivatedAbility {
            cost: ActivationCost {
                generic: 2,
                colored: [0, 0, 0, 0, 0, 0],
                mana_component: true,
                tap: false,
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::AttachSource],
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            cycling: false,
            sorcery: true,
            exhaust: false,
            once_per_turn: false,
        },
    ],
    ..CardRules::EMPTY
};
