pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::DISCARD),
            tap: true,
            ..ActivationCost::mana(ManaCost::ZERO)
        },
        &[
            Instruction::ActivationX,
            Instruction::SelectLibrary(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Kinds(CREATURE_KIND),
                    optional: true,
                    reveal: false,
                    remainder: LibraryRemainder::BottomRandom,
                },
                look: LibraryLook::ChosenX,
                destination: LibraryPickDestination::Battlefield,
                public: false,
                maximum_mana_value: Some(AmountValue::ChosenX),
            }),
        ],
    )],
    ..CardRules::EMPTY
};
