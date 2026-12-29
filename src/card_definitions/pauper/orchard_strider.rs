pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 4),
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(5246),
        2,
    )])],
    activated: &[ActivatedAbility::cycling_with(
        ManaCost::with_symbols(1, &[ChoiceColor::Green]),
        &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::BasicLand,
            1,
        ))],
    )],
    ..CardRules::EMPTY
};
