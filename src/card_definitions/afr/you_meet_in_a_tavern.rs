pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Form a Party",
            targets: TargetPlan::NONE,
            program: &[Instruction::SelectLibrary(LibrarySelectionSpec {
                look: 5,
                count: LibrarySelectionCount::Fixed(5),
                filter: LibrarySelectionFilter::Kinds(1),
                optional: true,
                reveal: true,
                remainder: LibraryRemainder::BottomRandom,
            })],
        },
        SpellMode {
            text: "Start a Brawl",
            targets: TargetPlan::NONE,
            program: &[Instruction::grow_creatures(CreatureSet::YOURS, 2, 2)],
        },
    ]),

    ..CardRules::EMPTY
};
