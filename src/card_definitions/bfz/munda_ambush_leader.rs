pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::HASTE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::enters_you(EntryPredicate::SourceOr(&EntryPredicate::subtypes(&[
            "Ally",
        ]))),
        &[
            Instruction::may_if(OptionalCondition::LibraryNotEmpty, 1),
            Instruction::SelectLibrary(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    count: LibrarySelectionCount::All,
                    filter: LibrarySelectionFilter::Subtype("Ally"),
                    optional: true,
                    reveal: true,
                    remainder: LibraryRemainder::BottomAny,
                },
                look: LibraryLook::Fixed(4),
                destination: LibraryPickDestination::Top,
                public: false,
                maximum_mana_value: None,
            }),
        ],
    )],
    ..CardRules::EMPTY
};
