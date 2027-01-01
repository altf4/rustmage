pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            life: 1,
            ..ActivationCost::TAP.with_self_sacrifice()
        },
        &[Instruction::search(SearchSpec::to_battlefield(
            SearchFilter::AnyOf(&[
                SearchFilter::Subtype("Mountain"),
                SearchFilter::Subtype("Forest"),
            ]),
            1,
            false,
        ))],
    )],
    ..CardRules::EMPTY
};
