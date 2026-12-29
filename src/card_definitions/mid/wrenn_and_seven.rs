pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(1),
                &[Instruction::SelectLibrary(LibrarySelectionEffect {
                    spec: LibrarySelectionSpec {
                        count: LibrarySelectionCount::All,
                        filter: LibrarySelectionFilter::Kinds(LAND_KIND),
                        optional: false,
                        reveal: true,
                        remainder: LibraryRemainder::Graveyard,
                    },
                    look: LibraryLook::Fixed(4),
                    destination: LibraryPickDestination::Hand,
                    public: true,
                    maximum_mana_value: None,
                })],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(0),
                &[Instruction::PutHandLands {
                    maximum: AmountValue::Stat(StatValue::ControllerHandSize),
                    tapped: true,
                }],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-3),
                &[Instruction::create_tokens(Card::from_catalogue_id(8116), 1)],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-8),
                &[
                    Instruction::ReturnOwnGraveyardKindsToHand(PERMANENT_KINDS),
                    Instruction::CreateEmblem(Card::from_catalogue_id(8120)),
                ],
            )
        },
    ],
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
