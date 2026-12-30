pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
            LibraryLook::Fixed(5),
            LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::AnyOf(&[
                    LibrarySelectionFilter::Subtype("Dinosaur"),
                    LibrarySelectionFilter::Kinds(LAND_KIND),
                ]),
                optional: true,
                reveal: true,
                remainder: LibraryRemainder::BottomAny,
            },
        ))],
    ),
    ..CardRules::EMPTY
};
