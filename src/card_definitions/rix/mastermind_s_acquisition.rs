pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted(
            "Search your library and put a card into your hand",
            &[Instruction::search_required(SearchSpec {
                filter: SearchFilter::Any,
                maximum: 1,
                destination: SearchDestination::Hand,
                tapped: false,
                reveal: false,
            })],
        ),
        SpellMode::untargeted(
            "Put a card you own from outside the game into your hand",
            &[Instruction::ChooseOutsideGameCard],
        ),
    ]),
    ..CardRules::EMPTY
};
