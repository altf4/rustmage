pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            sacrifice: true,
            ..ActivationCost::mana(generic(1))
        },
        &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::AnyOf(&[
                SearchFilter::AllOf(&[SearchFilter::Artifact, SearchFilter::HasManaAbility]),
                SearchFilter::BasicLand,
            ]),
            1,
        ))],
    )],
    ..CardRules::EMPTY
};
