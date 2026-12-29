pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(1)).with_self_sacrifice(),
            &[Instruction::search(SearchSpec::to_battlefield(
                SearchFilter::AllOf(&[
                    SearchFilter::BasicLand,
                    SearchFilter::AnyOf(&[
                        SearchFilter::Subtype("Mountain"),
                        SearchFilter::Subtype("Forest"),
                        SearchFilter::Subtype("Plains"),
                    ]),
                ]),
                1,
                true,
            ))],
        ),
    ],
    ..CardRules::EMPTY
};
