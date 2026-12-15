pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    keywords: Keywords::FLASH,
    enters: Counters {
        plus_one: 3,
        ..CardRules::EMPTY.enters
    },
    ..CardRules::EMPTY
};
