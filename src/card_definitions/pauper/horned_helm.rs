const BONUS: EquipmentSpec = EquipmentSpec {
    stats: Stats {
        power: 1,
        toughness: 1,
    },
    keywords: Keywords::TRAMPLE,
};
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
                generic: 0,
                colored: [0, 0, 0, 0, 2, 0],
                mana_component: true,
                ..ActivationCost::ZERO
            },
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            targets: one(TargetRule::creature_you_control()),
            program: &[Instruction::AttachSource],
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
            StaticAbilityFragment::AttachmentStats(BONUS.stats),
            StaticAbilityFragment::AttachmentKeywords(BONUS.keywords),
        ],
    }],
    extras: &CardExtras {
        equipment: Some(BONUS),
        ..CardExtras::EMPTY
    },

    ..CardRules::EMPTY
};
