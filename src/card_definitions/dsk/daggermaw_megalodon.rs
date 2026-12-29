pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 7),
    activated: &[ActivatedAbility::cycling_with(
        generic(2),
        &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::Subtype("Island"),
            1,
        ))],
    )],
    keywords: Keywords::VIGILANCE,
    ..CardRules::EMPTY
};
