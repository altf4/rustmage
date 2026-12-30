pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::ManaValueExactly {
            base: &TargetRule::ARTIFACT_OR_ENCHANTMENT,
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
