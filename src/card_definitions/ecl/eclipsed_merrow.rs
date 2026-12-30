pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::enters(&[Instruction::SelectLibrary(
        LibrarySelectionEffect::to_hand(
            LibraryLook::Fixed(4),
            LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::AnyOf(&[
                    LibrarySelectionFilter::Subtype("Merfolk"),
                    LibrarySelectionFilter::Subtype("Plains"),
                    LibrarySelectionFilter::Subtype("Island"),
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
                &[ChoiceColor::White, ChoiceColor::Blue, ChoiceColor::Blue],
            ),
            ManaCost::with_symbols(
                0,
                &[ChoiceColor::White, ChoiceColor::White, ChoiceColor::Blue],
            ),
            ManaCost::with_symbols(0, &[ChoiceColor::White; 3]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
