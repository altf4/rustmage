pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::enters(&[Instruction::SelectLibrary(
        LibrarySelectionEffect::to_hand(
            LibraryLook::Fixed(4),
            LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::AnyOf(&[
                    LibrarySelectionFilter::Subtype("Goblin"),
                    LibrarySelectionFilter::Subtype("Swamp"),
                    LibrarySelectionFilter::Subtype("Mountain"),
                ]),
                optional: true,
                reveal: true,
                remainder: LibraryRemainder::BottomRandom,
            },
        ),
    )])],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(0, &[ChoiceColor::Black, ChoiceColor::Red, ChoiceColor::Red]),
            ManaCost::with_symbols(
                0,
                &[ChoiceColor::Black, ChoiceColor::Black, ChoiceColor::Red],
            ),
            ManaCost::with_symbols(0, &[ChoiceColor::Black; 3]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
