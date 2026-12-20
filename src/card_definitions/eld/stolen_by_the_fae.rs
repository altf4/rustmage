pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::ManaValueExactly {
            base: &TargetRule::Creature,
            amount: AmountValue::ChosenX,
            value: None,
        }),
        &[
            Instruction::ReturnToHand,
            Instruction::CreateTokensScaled {
                token: Card::from_catalogue_id(5286),
                amount: AmountValue::ChosenX,
                tapped: false,
            },
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
