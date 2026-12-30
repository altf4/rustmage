pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::HEXPROOF,
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::BLUE],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
