pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter::CREATURE)),
                ..ActivationCost::mana_and_tap(generic(2))
            },
            &[Instruction::SearchSacrificedCreatureTypeAndManaValue { increment: 1 }],
        )
    }],
    ..CardRules::EMPTY
};
