pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(usize::MAX, TargetRule::Any),
        &[
            Instruction::UpToTargets(AmountValue::ChosenX),
            Instruction::damage_amount(AmountValue::Multiple {
                value: &AmountValue::ChosenX,
                factor: 5,
            }),
        ],
    ),
    extras: &CardExtras {
        x_symbols: 3,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
