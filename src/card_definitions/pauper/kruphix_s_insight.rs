pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SelectLibraryTo(LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
                look: 6,
                count: LibrarySelectionCount::Fixed(3),
                filter: LibrarySelectionFilter::Kinds(32),
                optional: true,
                reveal: true,
                remainder: LibraryRemainder::Graveyard,
            },
            look: LibraryLook::Fixed(6),
            destination: LibraryPickDestination::Hand,
            public: true,
            maximum_mana_value: None,
        })],
    ),
    ..CardRules::EMPTY
};
