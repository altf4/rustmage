pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(5327),
        1,
    )])],
    activated: &[ActivatedAbility::cycling_with(
        generic(2),
        &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::Subtype("Forest"),
            1,
        ))],
    )],
    ..CardRules::EMPTY
};
