pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::WITHER,
    extras: &CardExtras {
        cost_alternatives: &[ManaCost {
            generic: 0,
            colored: [0, 0, 0, 0, 1, 0],
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
