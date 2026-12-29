pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FIRST_STRIKE,
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::WHITE],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
