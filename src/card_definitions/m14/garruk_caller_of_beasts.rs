pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::SelectLibraryToHandRememberCount(
                LibrarySelectionEffect {
                    spec: LibrarySelectionSpec {
                        count: LibrarySelectionCount::All,
                        filter: LibrarySelectionFilter::Kinds(CREATURE_KIND),
                        optional: false,
                        reveal: true,
                        remainder: LibraryRemainder::BottomAny,
                    },
                    look: LibraryLook::Fixed(5),
                    destination: LibraryPickDestination::Hand,
                    public: true,
                    maximum_mana_value: None,
                },
            )],
        ),
        ActivatedAbility::loyalty(
            -3,
            TargetPlan::NONE,
            &[Instruction::PutHandFiltered {
                filter: SearchFilter::AllOf(&[
                    SearchFilter::Creature,
                    SearchFilter::Colors(colors::GREEN),
                ]),
                skip: 0,
            }],
        ),
        ActivatedAbility::loyalty(
            -7,
            TargetPlan::NONE,
            &[Instruction::CreateEmblem(Card::from_catalogue_id(19959))],
        ),
    ],
    ..CardRules::EMPTY
};
