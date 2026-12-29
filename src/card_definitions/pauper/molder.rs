pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::ManaValueExactly {
            base: &object(16 | 32),
            amount: AmountValue::ChosenX,
            value: None,
        }),
        &[
            Instruction::DESTROY_WITHOUT_REGENERATION,
            Instruction::GainLife(PlayerSet::Controller, AmountValue::ChosenX),
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
