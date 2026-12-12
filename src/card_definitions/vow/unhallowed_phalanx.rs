pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 13),
    entry: EntryTapped::Always,
    ..CardRules::EMPTY
};
