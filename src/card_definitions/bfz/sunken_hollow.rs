pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessControlsBasicLands(2),
    ..CardRules::EMPTY
};
