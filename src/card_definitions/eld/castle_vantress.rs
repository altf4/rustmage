pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessControlsSubtype("Island"),
    activated: &[
        ActivatedAbility::TAP_BLUE,
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(2, &[ChoiceColor::Blue; 2])),
            &[Instruction::scry(2)],
        ),
    ],
    ..CardRules::EMPTY
};
