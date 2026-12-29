pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::PayLife(2),
    ..CardRules::EMPTY
};
