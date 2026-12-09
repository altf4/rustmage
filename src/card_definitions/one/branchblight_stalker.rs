pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    extras: &CardExtras {
        toxic: 2,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
