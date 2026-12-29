pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    triggers: &[TriggeredAbility::enters(&[Instruction::SelectLibrary(
        LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::Any,
                optional: false,
                reveal: false,
                remainder: LibraryRemainder::BottomRandom,
            },
            look: LibraryLook::Fixed(4),
            destination: LibraryPickDestination::Hideaway,
            public: false,
            maximum_mana_value: None,
        },
    )])],
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(2))
            },
            &[
                Instruction::IfAmountAtLeast {
                    value: AmountValue::Stat(StatValue::LegendaryCreaturesYouControl),
                    minimum: 4,
                    skip: 1,
                },
                Instruction::PlayHideaway,
            ],
        ),
    ],
    ..CardRules::EMPTY
};
