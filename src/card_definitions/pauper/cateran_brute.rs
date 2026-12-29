pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(2))
        },
        &[Instruction::search(SearchSpec::to_battlefield(
            SearchFilter::AllOf(&[
                SearchFilter::Subtype("Mercenary"),
                SearchFilter::KindsManaValue {
                    kinds: PERMANENT_KINDS,
                    minimum: 0,
                    maximum: 2,
                },
            ]),
            1,
            false,
        ))],
    )],
    ..CardRules::EMPTY
};
