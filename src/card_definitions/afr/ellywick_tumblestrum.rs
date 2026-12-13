pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                loyalty: Some(1),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::VentureIntoDungeon(&[
                Card::from_catalogue_id(8693),
                Card::from_catalogue_id(8694),
                Card::from_catalogue_id(8695),
            ])],
            sorcery: true,
            once_per_turn: false,
            cycling: false,
            exhaust: false,
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                loyalty: Some(-2),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::SelectLibraryToHandGainLifeIfLegendary {
                effect: LibrarySelectionEffect {
                    spec: LibrarySelectionSpec {
                        look: 6,
                        count: LibrarySelectionCount::Fixed(1),
                        filter: LibrarySelectionFilter::Kinds(1),
                        optional: true,
                        reveal: true,
                        remainder: LibraryRemainder::BottomRandom,
                    },
                    look: LibraryLook::Fixed(6),
                    destination: LibraryPickDestination::Hand,
                    public: false,
                    maximum_mana_value: None,
                },
                life: 3,
            }],
            sorcery: true,
            once_per_turn: false,
            cycling: false,
            exhaust: false,
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                loyalty: Some(-7),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateEmblem(Card::from_catalogue_id(8689))],
            sorcery: true,
            once_per_turn: false,
            cycling: false,
            exhaust: false,
        },
    ],
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },

    ..CardRules::EMPTY
};
