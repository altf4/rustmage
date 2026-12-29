pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::TAP_BLUE,
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(
                3,
                &[ChoiceColor::Blue, ChoiceColor::Black, ChoiceColor::Black],
            ))
            .with_self_sacrifice(),
            &[
                Instruction::mill(PlayerSet::Controller, 4),
                Instruction::ChooseGraveyardCreatureReturnTapped,
            ],
        ),
    ],
    ..CardRules::EMPTY
};
