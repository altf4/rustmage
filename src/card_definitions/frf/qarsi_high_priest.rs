pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter::OTHER_CREATURE)),
            ..ActivationCost::mana_and_tap(ManaCost::with_symbols(1, &[ChoiceColor::Black]))
        },
        &[Instruction::ManifestLibraryTop],
    )],
    ..CardRules::EMPTY
};
