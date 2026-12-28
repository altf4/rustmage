pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    entry: EntryTapped::Always,
    ..CardRules::EMPTY
};
