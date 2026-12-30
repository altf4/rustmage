pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::DISCARD),
                ..ActivationCost::TAP
            },
            &[Instruction::draw(1)],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(4, &[ChoiceColor::Red])),
            &[
                Instruction::RevealLibraryUntilMayCastFree(LibrarySelectionFilter::AllOf(&[
                    LibrarySelectionFilter::Nonlegendary,
                    LibrarySelectionFilter::ExcludingKinds(LAND_KIND),
                    LibrarySelectionFilter::ManaValueAtMost(3),
                ])),
                Instruction::BottomLookedLibraryRandom,
            ],
        ),
    ],
    ..CardRules::EMPTY
};
