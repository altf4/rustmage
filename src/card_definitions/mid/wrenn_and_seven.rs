pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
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
        ),
        ActivatedAbility::loyalty(
            0,
            TargetPlan::NONE,
            &[Instruction::PutHandLands {
                maximum: AmountValue::Stat(StatValue::ControllerHandSize),
                tapped: true,
            }],
        ),
        ActivatedAbility::loyalty(
            -3,
            TargetPlan::NONE,
            &[Instruction::create_tokens(Card::from_catalogue_id(8116), 1)],
        ),
        ActivatedAbility::loyalty(
            -8,
            TargetPlan::NONE,
            &[
                Instruction::ReturnOwnGraveyardKindsToHand(PERMANENT_KINDS),
                Instruction::CreateEmblem(Card::from_catalogue_id(8120)),
            ],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
