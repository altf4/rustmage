pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentKeywords(Keywords::FLYING)],
    }],
    activated: &[
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::GrantKeywords {
                    subject: Subject::Attached,
                    keywords: Keywords::CANT_BE_BLOCKED,
                },
                Instruction::SacrificeAttachedAtNextEndStep,
            ],
            sorcery: false,
            exhaust: false,
            once_per_turn: false,
            cycling: false,
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                generic: 1,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::creature_you_control()),
            program: &[Instruction::AttachSource],
            sorcery: true,
            exhaust: false,
            once_per_turn: false,
            cycling: false,
        },
    ],
    ..CardRules::EMPTY
};
