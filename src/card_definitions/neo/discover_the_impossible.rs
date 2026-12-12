pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::SelectLibraryTo(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    look: 5,
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Any,
                    optional: false,
                    reveal: false,
                    remainder: LibraryRemainder::BottomRandom,
                },
                look: LibraryLook::Fixed(5),
                destination: LibraryPickDestination::ExileFaceDownRemember { counter: None },
                public: false,
                maximum_mana_value: None,
            }),
            Instruction::CastRememberedExileOrHand {
                spell_kinds: 8,
                maximum_mana_value: 2,
            },
        ],
    ),
    ..CardRules::EMPTY
};
