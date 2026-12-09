pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::DrawScaled(
            PlayerSet::Controller,
            AmountValue::ChosenX,
        )],
    ),
    extras: &CardExtras {
        has_convoke: true,
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
