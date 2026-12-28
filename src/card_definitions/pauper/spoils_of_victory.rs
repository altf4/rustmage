pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::search(SearchSpec::to_battlefield(
            SearchFilter::AnyOf(&[
                SearchFilter::Subtype("Plains"),
                SearchFilter::Subtype("Island"),
                SearchFilter::Subtype("Swamp"),
                SearchFilter::Subtype("Mountain"),
                SearchFilter::Subtype("Forest"),
            ]),
            1,
            false,
        ))],
    ),
    ..CardRules::EMPTY
};
