pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SelectLibraryTo(LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
                look: 7,
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::Kinds(1),
                optional: true,
                reveal: false,
                remainder: LibraryRemainder::BottomRandom,
            },
            look: LibraryLook::Fixed(7),
            destination: LibraryPickDestination::BattlefieldWithCountersAtMost {
                maximum_mana_value: 3,
                counters: &[(CounterKind::PlusOne, 3)],
            },
            public: false,
            maximum_mana_value: None,
        })],
    ),
    ..CardRules::EMPTY
};
