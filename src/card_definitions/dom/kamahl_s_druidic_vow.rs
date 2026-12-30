pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SelectLibrary(LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
                count: LibrarySelectionCount::All,
                filter: LibrarySelectionFilter::AnyOf(&[
                    LibrarySelectionFilter::Kinds(LAND_KIND),
                    LibrarySelectionFilter::AllOf(&[
                        LibrarySelectionFilter::Legendary,
                        LibrarySelectionFilter::Permanent,
                    ]),
                ]),
                optional: true,
                reveal: false,
                remainder: LibraryRemainder::Graveyard,
            },
            look: LibraryLook::ChosenX,
            destination: LibraryPickDestination::Battlefield,
            public: false,
            maximum_mana_value: Some(AmountValue::ChosenX),
        })],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
