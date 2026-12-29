pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessControlsSubtype("Mountain"),
    activated: &[
        ActivatedAbility::TAP_RED,
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(1, &[ChoiceColor::Red; 2])),
            &[Instruction::grow_group(
                BattlefieldGroup::YOUR_CREATURES,
                1,
                0,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
