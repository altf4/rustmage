pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    entry: EntryTapped::Always,
    ..CardRules::EMPTY
};
