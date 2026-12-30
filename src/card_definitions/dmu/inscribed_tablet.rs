pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana_and_tap(generic(1)).with_self_sacrifice(),
        &[
            Instruction::SelectLibraryToHandRememberCount(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Kinds(LAND_KIND),
                    optional: false,
                    reveal: true,
                    remainder: LibraryRemainder::BottomRandom,
                },
                look: LibraryLook::Fixed(5),
                destination: LibraryPickDestination::Hand,
                public: true,
                maximum_mana_value: None,
            }),
            Instruction::IfAmountAtLeast {
                value: AmountValue::MovedCountShortfall(1),
                minimum: 1,
                skip: 1,
            },
            Instruction::draw(1),
        ],
    )],
    ..CardRules::EMPTY
};
