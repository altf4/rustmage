pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::enters(&[Instruction::SelectLibrary(
        LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::Any,
                optional: true,
                reveal: false,
                remainder: LibraryRemainder::Graveyard,
            },
            look: LibraryLook::Fixed(3),
            destination: LibraryPickDestination::Top,
            public: false,
            maximum_mana_value: None,
        },
    )])],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(4, &[ChoiceColor::Green]),
            ManaCost::with_symbols(4, &[ChoiceColor::Black]),
            ManaCost::with_symbols(2, &[ChoiceColor::Black, ChoiceColor::Green]),
            ManaCost::with_symbols(4, &[ChoiceColor::Blue]),
            ManaCost::with_symbols(2, &[ChoiceColor::Blue, ChoiceColor::Green]),
            ManaCost::with_symbols(2, &[ChoiceColor::Blue, ChoiceColor::Black]),
            ManaCost::with_symbols(
                0,
                &[ChoiceColor::Blue, ChoiceColor::Black, ChoiceColor::Green],
            ),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
