pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Destroy X target artifacts and/or enchantments.",
            targets: TargetPlan::up_to(usize::MAX, TargetRule::ARTIFACT_OR_ENCHANTMENT),
            program: &[Instruction::TargetsExactlyX, Instruction::DESTROY],
        },
        SpellMode {
            text: "Target player gains twice X life.",
            targets: one(TargetRule::PLAYER),
            program: &[Instruction::GainLife(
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
