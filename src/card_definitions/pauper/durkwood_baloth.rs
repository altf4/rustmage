pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    extras: &CardExtras {
        suspend: Some(SuspendCost {
            time: 5,
            cost: ManaCost::with_symbols(0, &[ChoiceColor::Green]),
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
