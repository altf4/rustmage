pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(1),
                ..ActivationCost::ZERO
            },
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            once_per_turn: false,
            sorcery: true,
            exhaust: false,
            cycling: false,
            targets: TargetPlan::Groups(&[
                TargetSpec::up_to(1, TargetRule::ARTIFACT),
                TargetSpec::up_to(1, TargetRule::CREATURE),
                TargetSpec::up_to(1, TargetRule::LAND),
            ]),
            program: &[
                Instruction::UntapOwnAndTapOtherTargets,
                Instruction::gain_life(2),
            ],
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-2),
                ..ActivationCost::ZERO
            },
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            once_per_turn: false,
            sorcery: true,
            exhaust: false,
            cycling: false,
            targets: TargetPlan::NONE,
            program: &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
                LibraryLook::Fixed(3),
                LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Any,
                    optional: false,
                    reveal: false,
                    remainder: LibraryRemainder::BottomAny,
                },
            ))],
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-7),
                ..ActivationCost::ZERO
            },
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            once_per_turn: false,
            sorcery: true,
            exhaust: false,
            cycling: false,
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateEmblem(Card::from_catalogue_id(8119))],
        },
    ],
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
