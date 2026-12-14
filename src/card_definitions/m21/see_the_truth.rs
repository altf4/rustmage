pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfCastFromNonHand { skip: 2 },
            Instruction::SelectLibrary(LibrarySelectionSpec {
                look: 3,
                count: LibrarySelectionCount::Fixed(0),
                filter: LibrarySelectionFilter::Any,
                optional: false,
                reveal: false,
                remainder: LibraryRemainder::Hand,
            }),
            Instruction::Skip(1),
            Instruction::SelectLibrary(LibrarySelectionSpec {
                look: 3,
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::Any,
                optional: false,
                reveal: false,
                remainder: LibraryRemainder::BottomAny,
            }),
        ],
    ),
    ..CardRules::EMPTY
};
