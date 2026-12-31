pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[ActivatedAbility::TAP_GREEN],
    triggers: &[TriggeredAbility::enters(&[
        Instruction::may_if(OptionalCondition::LibraryNotEmpty, 1),
        Instruction::SelectLibrary(LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::BasicLand,
                optional: true,
                reveal: true,
                remainder: LibraryRemainder::BottomAny,
            },
            look: LibraryLook::Fixed(5),
            destination: LibraryPickDestination::Top,
            public: false,
            maximum_mana_value: None,
        }),
    ])],
    ..CardRules::EMPTY
};
