pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::ManaValueExactly {
            base: &object(48),
            amount: AmountValue::ChosenX,
            value: None,
        }),
        &[
            Instruction::DestroyWithoutRegeneration,
            Instruction::GainLifeScaled(PlayerSet::Controller, AmountValue::ChosenX),
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
