pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Any,
            min: 0,
            max: usize::MAX,
        }),
        &[Instruction::DamageScaled(AmountValue::Multiple {
            value: &AmountValue::ChosenX,
            factor: 5,
        })],
    ),
    extras: &CardExtras {
        x_symbols: 3,
        targets_up_to_x: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
