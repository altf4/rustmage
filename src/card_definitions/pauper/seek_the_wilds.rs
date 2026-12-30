pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
            LibraryLook::Fixed(4),
            LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::Kinds(CREATURE_KIND | LAND_KIND),
                optional: true,
                reveal: true,
                remainder: LibraryRemainder::BottomAny,
            },
        ))],
    ),
    ..CardRules::EMPTY
};
