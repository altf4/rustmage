pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::SelectLibrary(LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::Any,
                optional: false,
                reveal: false,
                remainder: LibraryRemainder::BottomRandom,
            },
            look: LibraryLook::Fixed(5),
            destination: LibraryPickDestination::Hideaway,
            public: false,
            maximum_mana_value: None,
        })]),
        TriggeredAbility::untargeted(
            TriggerCondition::FirstCardDrawnInOwnDrawStep,
            &[
                Instruction::draw(1),
                Instruction::IfAmountAtLeast {
                    value: AmountValue::Stat(StatValue::ControllerHandSize),
                    minimum: 9,
                    skip: 1,
                },
                Instruction::PlayHideaway,
            ],
        ),
    ],
    ..CardRules::EMPTY
};
