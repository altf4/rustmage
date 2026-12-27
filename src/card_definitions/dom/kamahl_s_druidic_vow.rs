pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SelectLibraryTo(LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
                look: 0,
                count: LibrarySelectionCount::All,
                filter: LibrarySelectionFilter::AnyOf(&[
                    LibrarySelectionFilter::Kinds(2),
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
