pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    entry: EntryTapped::Always,
    keywords: Keywords::FLASH,
    ..CardRules::EMPTY
};
