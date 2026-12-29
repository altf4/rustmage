pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter::ARTIFACT)),
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::White]))
            },
            &[Instruction::SearchSacrificedManaValue {
                kinds: ARTIFACT_KIND,
                increment: 1,
            }],
        )
    }],

    ..CardRules::EMPTY
};
