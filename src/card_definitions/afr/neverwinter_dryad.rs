pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(generic(2))
        },
        &[Instruction::search(SearchSpec::to_battlefield(
            SearchFilter::AllOf(&[SearchFilter::BasicLand, SearchFilter::Subtype("Forest")]),
            1,
            true,
        ))],
    )],

    ..CardRules::EMPTY
};
