pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(2)).with_self_sacrifice(),
        &[Instruction::search(SearchSpec::to_battlefield(
            SearchFilter::AllOf(&[SearchFilter::BasicLand, SearchFilter::Subtype("Forest")]),
            1,
            true,
        ))],
    )],

    ..CardRules::EMPTY
};
