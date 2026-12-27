pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SelectLibrary(LibrarySelectionSpec {
            look: 5,
            count: LibrarySelectionCount::Fixed(1),
            filter: LibrarySelectionFilter::Historic,
            optional: true,
            reveal: true,
            remainder: LibraryRemainder::BottomRandom,
        })],
    ),
    ..CardRules::EMPTY
};
