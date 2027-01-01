pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SelectLibrary(LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::Any,
                optional: false,
                reveal: false,
                remainder: LibraryRemainder::OptionalBottom,
            },
            look: LibraryLook::Fixed(2),
            destination: LibraryPickDestination::Manifest,
            public: false,
            maximum_mana_value: None,
        })],
    ),
    ..CardRules::EMPTY
};
