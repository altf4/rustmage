pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost {
                sacrifice: true,
                ..ActivationCost::TAP
            },
            &[Instruction::search(SearchSpec::to_battlefield(
                SearchFilter::AllOf(&[
                    SearchFilter::BasicLand,
                    SearchFilter::AnyOf(&[
                        SearchFilter::Subtype("Forest"),
                        SearchFilter::Subtype("Plains"),
                        SearchFilter::Subtype("Island"),
                    ]),
                ]),
                1,
                true,
            ))],
        ),
        ActivatedAbility::cycling(ManaCost::with_symbols(
            0,
            &[ChoiceColor::White, ChoiceColor::Blue, ChoiceColor::Green],
        )),
    ],
    ..CardRules::EMPTY
};
