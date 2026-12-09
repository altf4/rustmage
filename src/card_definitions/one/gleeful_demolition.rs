pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(16)),
        &[
            Instruction::DestroyThenRememberIfControlled,
            Instruction::IfAmountAtLeast {
                value: AmountValue::MovedCount,
                minimum: 1,
                skip: 1,
            },
            Instruction::CreateTokens {
                token: Card::from_catalogue_id(5343),
                amount: 3,
                tapped: false,
            },
        ],
    ),
    ..CardRules::EMPTY
};
