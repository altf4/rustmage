pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter::ARTIFACT)),
                ..ActivationCost::mana_and_tap(ManaCost::WHITE)
            },
            &[Instruction::SearchSacrificedManaValue {
                kinds: ARTIFACT_KIND,
                increment: 1,
            }],
        )
    }],

    ..CardRules::EMPTY
};
