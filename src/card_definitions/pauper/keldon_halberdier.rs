pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 1),
    keywords: Keywords::FIRST_STRIKE,
    extras: &CardExtras {
        suspend: Some(SuspendCost {
            time: 4,
            cost: ManaCost {
                generic: 0,
                colored: [0, 0, 0, 1, 0, 0],
            },
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
