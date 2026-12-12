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
            targets: TargetPlan::NONE,
            program: &[Instruction::SelectLibraryTo(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    look: 4,
                    count: LibrarySelectionCount::All,
                    filter: LibrarySelectionFilter::Kinds(2),
                    optional: false,
                    reveal: true,
                    remainder: LibraryRemainder::Graveyard,
                },
                look: LibraryLook::Fixed(4),
                destination: LibraryPickDestination::Hand,
                public: true,
                maximum_mana_value: None,
            })],
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(0),
                ..ActivationCost::ZERO
            },
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            once_per_turn: false,
            sorcery: true,
            exhaust: false,
            cycling: false,
            targets: TargetPlan::NONE,
            program: &[Instruction::PutHandLands {
                maximum: AmountValue::Stat(StatValue::ControllerHandSize),
                tapped: true,
            }],
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-3),
                ..ActivationCost::ZERO
            },
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            once_per_turn: false,
            sorcery: true,
            exhaust: false,
            cycling: false,
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokens {
                token: Card::from_catalogue_id(8116),
                amount: 1,
                tapped: false,
            }],
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-8),
                ..ActivationCost::ZERO
            },
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            once_per_turn: false,
            sorcery: true,
            exhaust: false,
            cycling: false,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ReturnOwnGraveyardKindsToHand(1 | 2 | 16 | 32 | 64 | 256),
                Instruction::CreateEmblem(Card::from_catalogue_id(8120)),
            ],
        },
    ],
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
