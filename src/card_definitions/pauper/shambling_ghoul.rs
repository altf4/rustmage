pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    entry: EntryTapped::Always,
    ..CardRules::EMPTY
};
