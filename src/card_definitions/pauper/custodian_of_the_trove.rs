pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    entry: EntryTapped::Always,
    keywords: Keywords::DEFENDER,
    ..CardRules::EMPTY
};
