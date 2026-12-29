pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                sacrifice: true,
                ..ActivationCost::TAP
            },
            &[Instruction::search(SearchSpec::to_battlefield(
                SearchFilter::BasicLand,
                1,
                true,
            ))],
        ),
        ActivatedAbility::cycling_with(
            generic(4),
            &[Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::Subtype("Halfling"),
                1,
            ))],
        ),
    ],
    ..CardRules::EMPTY
};
