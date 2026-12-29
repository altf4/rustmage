pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(1),
                &[Instruction::VentureIntoDungeon(&[
                    Card::from_catalogue_id(8693),
                    Card::from_catalogue_id(8694),
                    Card::from_catalogue_id(8695),
                ])],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-2),
                &[Instruction::SelectLibraryToHandGainLifeIfLegendary {
                    effect: LibrarySelectionEffect::to_hand(
                        LibraryLook::Fixed(6),
                        LibrarySelectionSpec {
                            count: LibrarySelectionCount::Fixed(1),
                            filter: LibrarySelectionFilter::Kinds(CREATURE_KIND),
                            optional: true,
                            reveal: true,
                            remainder: LibraryRemainder::BottomRandom,
                        },
                    ),
                    life: 3,
                }],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-7),
                &[Instruction::CreateEmblem(Card::from_catalogue_id(8689))],
            )
        },
    ],
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },

    ..CardRules::EMPTY
};
