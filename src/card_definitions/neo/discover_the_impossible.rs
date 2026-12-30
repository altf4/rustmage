pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::SelectLibrary(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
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
                spell_kinds: INSTANT_KIND,
                maximum_mana_value: 2,
            },
        ],
    ),
    ..CardRules::EMPTY
};
