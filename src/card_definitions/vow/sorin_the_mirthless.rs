pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            cost: ActivationCost {
                generic: 0,
                colored: [0, 0, 0, 0, 0, 0],
                mana_component: false,
                tap: false,
                loyalty: Some(1),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::LookAtLibraryTops(PlayerSet::Controller),
                Instruction::MayIfLibraryNotEmpty { skip: 1 },
                Instruction::RevealTopToHandLoseManaValue,
            ],
            sorcery: true,
            once_per_turn: false,
            exhaust: false,
            cycling: false,
            guard: ActivationGuard::Always,
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            cost: ActivationCost {
                generic: 0,
                colored: [0, 0, 0, 0, 0, 0],
                mana_component: false,
                tap: false,
                loyalty: Some(-2),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokens {
                token: Card::from_catalogue_id(7802),
                amount: 1,
                tapped: false,
            }],
            sorcery: true,
            once_per_turn: false,
            exhaust: false,
            cycling: false,
            guard: ActivationGuard::Always,
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            cost: ActivationCost {
                generic: 0,
                colored: [0, 0, 0, 0, 0, 0],
                mana_component: false,
                tap: false,
                loyalty: Some(-7),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Any)),
            program: &[
                Instruction::Damage(13),
                Instruction::GainLife(PlayerSet::Controller, 13),
            ],
            sorcery: true,
            once_per_turn: false,
            exhaust: false,
            cycling: false,
            guard: ActivationGuard::Always,
        },
    ],
    ..CardRules::EMPTY
};
