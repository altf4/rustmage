pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(usize::MAX, TargetRule::Any),
        &[Instruction::DamageDivided {
            total: AmountValue::Sum(&[AmountValue::ChosenX, AmountValue::Fixed(1)]),
            remember_creatures: false,
        }],
    ),
    extras: &CardExtras {
        x_symbols: 2,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
