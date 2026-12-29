pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[Instruction::Discard(
            PlayerSet::Targeted,
            AmountValue::Fixed(3),
        )],
    ),
    extras: &CardExtras {
        suspend: Some(SuspendCost {
            time: 4,
            cost: ManaCost {
                generic: 0,
                colored: [0, 0, 1, 0, 0, 0],
            },
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
