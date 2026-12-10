pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Search(SearchSpec {
                filter: SearchFilter::AllOf(&[
                    SearchFilter::Land,
                    SearchFilter::AnyOf(&[
                        SearchFilter::Subtype("Plains"),
                        SearchFilter::Subtype("Island"),
                        SearchFilter::Subtype("Swamp"),
                        SearchFilter::Subtype("Mountain"),
                        SearchFilter::Subtype("Forest"),
                    ]),
                ]),
                maximum: 2,
                destination: SearchDestination::Battlefield,
                tapped: true,
                reveal: false,
            }),
            Instruction::SelectLibraryTo(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    look: 0,
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Any,
                    optional: true,
                    reveal: false,
                    remainder: LibraryRemainder::BottomRandom,
                },
                look: LibraryLook::Amount(AmountValue::Stat(StatValue::ControllerDomain)),
                destination: LibraryPickDestination::Top,
                public: false,
                maximum_mana_value: None,
            }),
        ],
    ),
    ..CardRules::EMPTY
};
