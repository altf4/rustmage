pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
            LibraryLook::Fixed(4),
            LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(2),
                filter: LibrarySelectionFilter::Any,
                optional: false,
                reveal: false,
                remainder: LibraryRemainder::Graveyard,
            },
        ))],
    ),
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
