pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::DamageForExcess(AmountValue::Sum(&[
                AmountValue::ChosenX,
                AmountValue::ChosenX,
            ])),
            Instruction::IfNoExcessDamage { skip: 1 },
            Instruction::create_tokens(Card(5296), 1),
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
