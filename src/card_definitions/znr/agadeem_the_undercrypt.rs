pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::PayLife(3),
    activated: &[ActivatedAbility::TAP_BLACK],
    ..CardRules::EMPTY
};
