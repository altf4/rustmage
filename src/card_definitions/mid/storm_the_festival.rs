pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SelectLibraryTo(LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
                look: 5,
                count: LibrarySelectionCount::Fixed(2),
                filter: LibrarySelectionFilter::AllOf(&[
                    LibrarySelectionFilter::Permanent,
                    LibrarySelectionFilter::ManaValueAtMost(5),
                ]),
                optional: true,
                reveal: false,
                remainder: LibraryRemainder::BottomRandom,
            },
            look: LibraryLook::Fixed(5),
            destination: LibraryPickDestination::Battlefield,
            public: false,
            maximum_mana_value: None,
        })],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost {
            generic: 7,
            colored: [0, 0, 0, 0, 3, 0],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
