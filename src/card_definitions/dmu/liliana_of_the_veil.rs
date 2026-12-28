pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(1),
                ..ActivationCost::ZERO
            },
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            targets: TargetPlan::NONE,
            program: &[Instruction::Discard(PlayerSet::Each, AmountValue::Fixed(1))],
            cycling: false,
            exhaust: false,
            once_per_turn: false,
            sorcery: true,
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-2),
                ..ActivationCost::ZERO
            },
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Player {
                opponent_only: false,
            })),
            program: &[Instruction::ChooseObjects {
                kind: EffectChoiceKind::Sacrifice,
                players: PlayerSet::Targeted,
                filter: SacrificeFilter::CREATURE,
                amount: 1,
                optional_skip: None,
            }],
            cycling: false,
            exhaust: false,
            once_per_turn: false,
            sorcery: true,
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-6),
                ..ActivationCost::ZERO
            },
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Player {
                opponent_only: false,
            })),
            program: &[Instruction::PartitionTargetPlayersPermanents],
            cycling: false,
            exhaust: false,
            once_per_turn: false,
            sorcery: true,
        },
    ],
    ..CardRules::EMPTY
};
