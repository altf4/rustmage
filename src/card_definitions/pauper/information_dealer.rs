pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::tap(&[Instruction::SelectLibrary(
        LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
                count: LibrarySelectionCount::All,
                filter: LibrarySelectionFilter::Any,
                optional: false,
                reveal: false,
                remainder: LibraryRemainder::Keep,
            },
            look: LibraryLook::Amount(AmountValue::Stat(StatValue::Count(CountFilter {
                subtype: Some("Wizard"),
                ..CountFilter::battlefield(CastRelation::Any, 0)
            }))),
            destination: LibraryPickDestination::Top,
            public: false,
            maximum_mana_value: None,
        },
    )])],
    ..CardRules::EMPTY
};
