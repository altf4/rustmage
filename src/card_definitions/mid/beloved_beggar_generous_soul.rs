pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    extras: &CardExtras {
        transforming_double_face: true,
        disturb_cost: Some(ManaCost {
            generic: 4,
            colored: [2, 0, 0, 0, 0, 0],
        }),
        ..CardExtras::EMPTY
    },
    keywords: Keywords::NONE,
    ..CardRules::EMPTY
};
