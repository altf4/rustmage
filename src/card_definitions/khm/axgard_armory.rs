pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::TAP_WHITE,
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(
                1,
                &[ChoiceColor::White, ChoiceColor::Red, ChoiceColor::Red],
            ))
            .with_self_sacrifice(),
            &[Instruction::SearchTwoQualitiesToHand(&[
                SearchFilter::Subtype("Aura"),
                SearchFilter::Subtype("Equipment"),
            ])],
        ),
    ],
    ..CardRules::EMPTY
};
