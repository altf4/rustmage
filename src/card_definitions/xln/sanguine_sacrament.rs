pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::GainLifeScaled(
                PlayerSet::Controller,
                AmountValue::Multiple {
                    value: &AmountValue::ChosenX,
                    factor: 2,
                },
            ),
            Instruction::PutSourceOnLibraryBottom,
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
