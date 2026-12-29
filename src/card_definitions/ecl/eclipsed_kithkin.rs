pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::enters(&[Instruction::SelectLibrary(
        LibrarySelectionEffect::to_hand(
            LibraryLook::Fixed(4),
            LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::AnyOf(&[
                    LibrarySelectionFilter::Subtype("Kithkin"),
                    LibrarySelectionFilter::Subtype("Forest"),
                    LibrarySelectionFilter::Subtype("Plains"),
                ]),
                optional: true,
                reveal: true,
                remainder: LibraryRemainder::BottomRandom,
            },
        ),
    )])],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(0, &[ChoiceColor::White, ChoiceColor::Green]),
            ManaCost::with_symbols(0, &[ChoiceColor::White; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
