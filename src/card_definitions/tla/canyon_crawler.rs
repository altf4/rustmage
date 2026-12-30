pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(5246),
        1,
    )])],
    activated: &[ActivatedAbility::cycling_with(
        generic(2),
        &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::Subtype("Swamp"),
            1,
        ))],
    )],
    keywords: Keywords::DEATHTOUCH,
    ..CardRules::EMPTY
};
