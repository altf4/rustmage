pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        suspend: Some(SuspendCost {
            time: 4,
            cost: ManaCost {
                generic: 1,
                colored: [0, 1, 0, 0, 0, 0],
            },
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
