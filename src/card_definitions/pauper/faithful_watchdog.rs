pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    enters: Counters {
        plus_one: 3,
        ..CardRules::EMPTY.enters
    },
    keywords: Keywords::VIGILANCE,
    ..CardRules::EMPTY
};
