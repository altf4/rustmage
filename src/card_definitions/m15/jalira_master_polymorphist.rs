pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter::OTHER_CREATURE)),
            ..ActivationCost::mana_and_tap(ManaCost::with_symbols(2, &[ChoiceColor::Blue]))
        },
        &[Instruction::RevealUntilMatchToBattlefieldRememberCount(
            LibrarySelectionFilter::AllOf(&[
                LibrarySelectionFilter::Kinds(CREATURE_KIND),
                LibrarySelectionFilter::Nonlegendary,
            ]),
        )],
    )],
    ..CardRules::EMPTY
};
