const HUMAN: Card = Card::from_catalogue_id(5254);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessControlsSubtype("Plains"),
    activated: &[
        ActivatedAbility::TAP_WHITE,
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(2, &[ChoiceColor::White; 2])),
            &[Instruction::create_tokens(HUMAN, 1)],
        ),
    ],
    ..CardRules::EMPTY
};
