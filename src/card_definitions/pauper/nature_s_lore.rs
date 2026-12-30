pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::search(SearchSpec::to_battlefield(
            SearchFilter::Subtype("Forest"),
            1,
            false,
        ))],
    ),
    ..CardRules::EMPTY
};
