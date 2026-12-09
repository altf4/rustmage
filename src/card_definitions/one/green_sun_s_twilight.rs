pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SelectLibraryTo(LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
                look: 0,
                count: LibrarySelectionCount::DistinctCardTypes(1 | 2),
                filter: LibrarySelectionFilter::Kinds(1 | 2),
                optional: false,
                reveal: true,
                remainder: LibraryRemainder::BottomRandom,
            },
            look: LibraryLook::Amount(AmountValue::Sum(&[
                AmountValue::ChosenX,
                AmountValue::Fixed(1),
            ])),
            destination: LibraryPickDestination::HandOrBattlefieldAtAmount {
                value: AmountValue::ChosenX,
                minimum: 5,
            },
            public: true,
            maximum_mana_value: None,
        })],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
