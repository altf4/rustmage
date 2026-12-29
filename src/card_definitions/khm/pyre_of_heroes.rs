pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter::CREATURE)),
                tap: true,
                ..ActivationCost::mana(generic(2))
            },
            &[Instruction::SearchSacrificedCreatureTypeAndManaValue { increment: 1 }],
        )
    }],
    ..CardRules::EMPTY
};
