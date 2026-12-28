pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                generic: 1,
                colored: [0, 0, 0, 0, 0, 0],
                mana_component: true,
                ..ActivationCost::ZERO
            },
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            targets: one(TargetRule::creature_you_control()),
            program: &[Instruction::AttachSource],
            sorcery: true,
            cycling: false,
            exhaust: false,
            once_per_turn: false,
        },
        ActivatedAbility {
            cost: ActivationCost {
                generic: 2,
                colored: [0, 0, 0, 1, 0, 0],
                mana_component: true,
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            targets: one(TargetRule::Any),
            program: &[Instruction::Damage(3)],
            sorcery: false,
            cycling: false,
            exhaust: false,
            once_per_turn: false,
        },
    ],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::attachment_stats(1, 0),
            StaticAbilityFragment::AttachmentKeywords(Keywords::TRAMPLE),
        ],
    }],

    ..CardRules::EMPTY
};
