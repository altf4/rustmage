pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SelectLibrary(LibrarySelectionSpec {
            look: 5,
            count: LibrarySelectionCount::All,
            filter: LibrarySelectionFilter::Kinds(1),
            optional: true,
            reveal: true,
            remainder: LibraryRemainder::BottomAny,
        })],
    ),
    ..CardRules::EMPTY
};
