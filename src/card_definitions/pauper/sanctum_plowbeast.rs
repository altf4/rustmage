pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 6),
    keywords: Keywords::DEFENDER,
    activated: &[
        ActivatedAbility::cycling_with(
            generic(2),
            &[Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::Subtype("Plains"),
                1,
            ))],
        ),
        ActivatedAbility::cycling_with(
            generic(2),
            &[Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::Subtype("Island"),
                1,
            ))],
        ),
    ],
    ..CardRules::EMPTY
};
