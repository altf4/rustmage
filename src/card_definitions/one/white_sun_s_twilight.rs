pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::GainLifeScaled(PlayerSet::Controller, AmountValue::ChosenX),
            Instruction::CreateTokensScaledRememberEntrants {
                token: Card(6677),
                amount: AmountValue::ChosenX,
                tapped: false,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::ChosenX,
                minimum: 5,
                skip: 1,
            },
            Instruction::DestroyCreaturesExceptRemembered,
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
