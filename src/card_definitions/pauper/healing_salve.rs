pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Target player gains 3 life.",
            targets: one(TargetRule::Player {
                opponent_only: false,
            }),
            program: &[Instruction::GainLife(
                PlayerSet::Targeted,
                AmountValue::Fixed(3),
            )],
        },
        SpellMode {
            text: "Prevent the next 3 damage that would be dealt to any target this turn.",
            targets: one(TargetRule::Any),
            program: &[Instruction::PreventNextDamageToTarget {
                amount: AmountValue::Fixed(3),
            }],
        },
    ]),
    ..CardRules::EMPTY
};
