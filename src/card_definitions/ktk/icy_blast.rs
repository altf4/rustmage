pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(usize::MAX, TargetRule::CREATURE),
        &[
            Instruction::TargetsExactlyX,
            Instruction::Tap(Subject::Targets),
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::ControlledCreaturePowerAtLeast {
                    minimum: 4,
                    other: false,
                }),
                minimum: 1,
                skip: 1,
            },
            Instruction::PreventNextControllerUntap(Subject::Targets),
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
