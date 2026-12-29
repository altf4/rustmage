// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 7,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                loyalty: Some(2),
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Player {
                opponent_only: true,
            }),
            program: &[Instruction::ExileTargetLibraryUntilNonlandFreeThisTurn],
            cycling: false,
            exhaust: false,
            sorcery: true,
            once_per_turn: false,
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                loyalty: Some(1),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::OpponentExilesHandCards(2)],
            cycling: false,
            exhaust: false,
            sorcery: true,
            once_per_turn: false,
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                loyalty: Some(-4),
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Union(&[
                TargetRule::Player {
                    opponent_only: true,
                },
                TargetRule::Object {
                    zone: TargetZone::Battlefield,
                    kinds: 65,
                    relation: 1,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
            ])),
            program: &[Instruction::damage(7)],
            cycling: false,
            exhaust: false,
            sorcery: true,
            once_per_turn: false,
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                loyalty: Some(-12),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::affect_group(
                BattlefieldGroup::Matching(&[BattlefieldFilter {
                    nonland: true,
                    ..BattlefieldFilter::OPPONENTS
                }]),
                BattlefieldGroupEffect::Exile,
            )],
            cycling: false,
            exhaust: false,
            sorcery: true,
            once_per_turn: false,
        },
    ],
    ..CardRules::EMPTY
};
