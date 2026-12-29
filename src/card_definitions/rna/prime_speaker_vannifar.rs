pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter::OTHER_CREATURE)),
                ..ActivationCost::TAP
            },
            &[Instruction::SearchSacrificedManaValue {
                kinds: CREATURE_KIND,
                increment: 1,
            }],
        )
    }],
    ..CardRules::EMPTY
};
