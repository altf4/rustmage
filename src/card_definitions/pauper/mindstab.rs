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
            cost: ManaCost::with_symbols(0, &[ChoiceColor::Black]),
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
