pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    activated: &[ActivatedAbility::cycling_with(
        generic(2),
        &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::Subtype("Plains"),
            1,
        ))],
    )],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
