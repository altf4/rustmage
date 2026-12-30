pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana_and_tap(generic(1)).with_self_sacrifice(),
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
