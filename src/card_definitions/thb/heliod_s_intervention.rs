pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Destroy X target artifacts and/or enchantments.",
            targets: TargetPlan::Single(TargetSpec {
                rule: object(16 | 32),
                min: 0,
                max: usize::MAX,
            }),
            program: &[Instruction::TargetsExactlyX, Instruction::DestroyAllTargets],
        },
        SpellMode {
            text: "Target player gains twice X life.",
            targets: one(TargetRule::Player {
                opponent_only: false,
            }),
            program: &[Instruction::GainLifeScaled(
                PlayerSet::Targeted,
                AmountValue::Multiple {
                    value: &AmountValue::ChosenX,
                    factor: 2,
                },
            )],
        },
    ]),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
