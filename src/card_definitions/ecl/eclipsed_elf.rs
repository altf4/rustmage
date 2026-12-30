pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::enters(&[Instruction::SelectLibrary(
        LibrarySelectionEffect::to_hand(
            LibraryLook::Fixed(4),
            LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::AnyOf(&[
                    LibrarySelectionFilter::Subtype("Elf"),
                    LibrarySelectionFilter::Subtype("Swamp"),
                    LibrarySelectionFilter::Subtype("Forest"),
                ]),
                optional: true,
                reveal: true,
                remainder: LibraryRemainder::BottomRandom,
            },
        ),
    )])],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(
                0,
                &[ChoiceColor::Black, ChoiceColor::Green, ChoiceColor::Green],
            ),
            ManaCost::with_symbols(
                0,
                &[ChoiceColor::Black, ChoiceColor::Black, ChoiceColor::Green],
            ),
            ManaCost::with_symbols(0, &[ChoiceColor::Black; 3]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
