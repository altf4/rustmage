pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Target player gains X life.",
            targets: one(TargetRule::Player {
                opponent_only: false,
            }),
            program: &[Instruction::GainLifeScaled(
                PlayerSet::Targeted,
                AmountValue::ChosenX,
            )],
        },
        SpellMode {
            text: "Prevent the next X damage that would be dealt to any target this turn.",
            targets: one(TargetRule::Any),
            program: &[Instruction::PreventNextDamageToTarget {
                amount: AmountValue::ChosenX,
            }],
        },
    ]),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
