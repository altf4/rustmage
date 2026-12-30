pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::SearchWithoutShuffle(SearchSpec::to_battlefield(
                SearchFilter::BasicLand,
                1,
                true,
            )),
            Instruction::SearchLibraryGraveyardDifferentNames(SearchSpec::reveal_to_hand(
                SearchFilter::Name("Nissa, Nature's Artisan"),
                1,
            )),
        ],
    ),
    ..CardRules::EMPTY
};
