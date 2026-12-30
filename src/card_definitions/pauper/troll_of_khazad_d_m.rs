pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    keywords: Keywords::MIN_THREE_BLOCKERS,
    activated: &[ActivatedAbility::cycling_with(
        generic(1),
        &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::Subtype("Swamp"),
            1,
        ))],
    )],
    ..CardRules::EMPTY
};
