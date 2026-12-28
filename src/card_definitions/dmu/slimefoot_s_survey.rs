pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::search(SearchSpec::to_battlefield(
                SearchFilter::AllOf(&[
                    SearchFilter::Land,
                    SearchFilter::AnyOf(&[
                        SearchFilter::Subtype("Plains"),
                        SearchFilter::Subtype("Island"),
                        SearchFilter::Subtype("Swamp"),
                        SearchFilter::Subtype("Mountain"),
                        SearchFilter::Subtype("Forest"),
                    ]),
                ]),
                2,
                true,
            )),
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
