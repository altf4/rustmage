pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SelectLibrary(LibrarySelectionSpec {
            look: 3,
            count: LibrarySelectionCount::Fixed(1),
            filter: LibrarySelectionFilter::Kinds(1 | 2),
            optional: true,
            reveal: true,
            remainder: LibraryRemainder::BottomAny,
        })],
    ),
    ..CardRules::EMPTY
};
