pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::search(SearchSpec::to_battlefield(
            SearchFilter::AllOf(&[SearchFilter::Snow, SearchFilter::Land]),
            1,
            true,
        ))],
    ),
    ..CardRules::EMPTY
};
