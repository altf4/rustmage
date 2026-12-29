pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SelectLibrary(LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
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
        flashback_cost: Some(ManaCost::with_symbols(7, &[ChoiceColor::Green; 3])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
