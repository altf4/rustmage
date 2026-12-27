pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::WITHER,
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost {
                generic: 2,
                colored: [1, 0, 1, 0, 0, 0],
            },
            ManaCost {
                generic: 2,
                colored: [0, 0, 2, 0, 0, 0],
            },
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
