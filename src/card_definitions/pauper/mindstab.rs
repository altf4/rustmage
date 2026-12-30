pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[Instruction::discard_from(
            PlayerSet::Targeted,
            AmountValue::Fixed(3),
        )],
    ),
    extras: &CardExtras {
        suspend: Some(SuspendCost {
            time: 4,
            cost: ManaCost::BLACK,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
