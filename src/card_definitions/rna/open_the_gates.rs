pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::AnyOf(&[SearchFilter::BasicLand, SearchFilter::Subtype("Gate")]),
            1,
        ))],
    ),
    ..CardRules::EMPTY
};
