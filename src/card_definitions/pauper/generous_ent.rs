pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 7),
    keywords: Keywords::REACH,
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(5246),
        1,
    )])],
    activated: &[ActivatedAbility::cycling_with(
        generic(1),
        &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::Subtype("Forest"),
            1,
        ))],
    )],
    ..CardRules::EMPTY
};
