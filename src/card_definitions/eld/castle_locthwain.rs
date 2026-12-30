pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessControlsSubtype("Swamp"),
    activated: &[
        ActivatedAbility::TAP_BLACK,
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(1, &[ChoiceColor::Black; 2])),
            &[
                Instruction::draw(1),
                Instruction::LoseLife(
                    PlayerSet::Controller,
                    AmountValue::Stat(StatValue::ControllerHandSize),
                ),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
