pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::search(SearchSpec::to_battlefield(
            SearchFilter::AnyOf(&[SearchFilter::BasicLand, SearchFilter::Subtype("Desert")]),
            2,
            true,
        ))],
    ),
    ..CardRules::EMPTY
};
