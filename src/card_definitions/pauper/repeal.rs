pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::ManaValueExactly {
            base: &TargetRule::NONLAND_PERMANENT,
            amount: AmountValue::ChosenX,
            value: None,
        }),
        &[Instruction::ReturnToHand, Instruction::draw(1)],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
