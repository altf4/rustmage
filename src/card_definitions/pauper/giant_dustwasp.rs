pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        suspend: Some(SuspendCost {
            time: 4,
            cost: ManaCost::with_symbols(1, &[ChoiceColor::Green]),
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
