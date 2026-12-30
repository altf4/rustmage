pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    activated: &[ActivatedAbility::cycling_with(
        generic(2),
        &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::Subtype("Mountain"),
            1,
        ))],
    )],
    keywords: Keywords::HASTE.union(Keywords::TRAMPLE),
    ..CardRules::EMPTY
};
