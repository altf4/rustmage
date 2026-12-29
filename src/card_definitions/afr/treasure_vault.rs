pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(ManaCost::ZERO).with_self_sacrifice(),
            &[
                Instruction::ActivationXWithMinimum {
                    symbols: 2,
                    minimum: 0,
                },
                Instruction::CreateTokens {
                    players: PlayerSet::Controller,
                    token: Card::from_catalogue_id(5302),
                    amount: AmountValue::ChosenX,
                    tapped: false,
                },
            ],
        ),
    ],
    ..CardRules::EMPTY
};
