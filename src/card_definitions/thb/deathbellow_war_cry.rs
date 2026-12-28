pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SearchDifferentNames(
            SearchSpec::to_battlefield(
                SearchFilter::AllOf(&[SearchFilter::Creature, SearchFilter::Subtype("Minotaur")]),
                4,
                false,
            ),
        )],
    ),
    ..CardRules::EMPTY
};
