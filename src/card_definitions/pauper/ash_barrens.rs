pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::cycling_with(
            generic(1),
            &[Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::BasicLand,
                1,
            ))],
        ),
    ],
    ..CardRules::EMPTY
};
