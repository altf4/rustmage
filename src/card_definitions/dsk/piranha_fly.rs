pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    entry: EntryTapped::Always,
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
