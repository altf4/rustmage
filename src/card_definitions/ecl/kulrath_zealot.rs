pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::exile_and_play_through_next_turn(1),
    ])],
    activated: &[ActivatedAbility::cycling_with(
        ManaCost::with_symbols(1, &[ChoiceColor::Red]),
        &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::BasicLand,
            1,
        ))],
    )],
    ..CardRules::EMPTY
};
