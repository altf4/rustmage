pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 1),
    keywords: Keywords::HASTE,
    activated: &[
        ActivatedAbility::cycling_with(
            generic(2),
            &[Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::Subtype("Swamp"),
                1,
            ))],
        ),
        ActivatedAbility::cycling_with(
            generic(2),
            &[Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::Subtype("Mountain"),
                1,
            ))],
        ),
    ],
    ..CardRules::EMPTY
};
