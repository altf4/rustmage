pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SelectLibrary(LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(2),
                filter: LibrarySelectionFilter::AllOf(&[
                    LibrarySelectionFilter::Kinds(CREATURE_KIND),
                    LibrarySelectionFilter::ManaValueAtMost(3),
                ]),
                optional: true,
                reveal: false,
                remainder: LibraryRemainder::BottomAny,
            },
            look: LibraryLook::Fixed(6),
            destination: LibraryPickDestination::Battlefield,
            public: false,
            maximum_mana_value: None,
        })],
    ),
    ..CardRules::EMPTY
};
