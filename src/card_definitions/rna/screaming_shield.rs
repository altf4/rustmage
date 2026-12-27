const SHIELD: EquipmentSpec = EquipmentSpec {
    stats: Stats {
        power: 0,
        toughness: 3,
    },
    keywords: Keywords::NONE,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::AttachmentStats(SHIELD.stats),
            StaticAbilityFragment::AttachmentActivation {
                ability: 0,
                tap_attachment: false,
            },
        ],
    }],
    activated: &[
        ActivatedAbility {
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            cost: ActivationCost {
                generic: 2,
                mana_component: true,
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Player {
                opponent_only: false,
            })),
            program: &[Instruction::Mill(PlayerSet::Targeted, MillAmount::Fixed(3))],
            sorcery: false,
            exhaust: false,
            cycling: false,
            once_per_turn: false,
        },
        ActivatedAbility {
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            cost: ActivationCost {
                generic: 3,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::creature_you_control())),
            program: &[Instruction::AttachSource],
            sorcery: true,
            exhaust: false,
            cycling: false,
            once_per_turn: false,
        },
    ],
    extras: &CardExtras {
        equipment: Some(SHIELD),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
