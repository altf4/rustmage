pub(in crate::cards) const RULES: CardRules = CardRules {
    // The three basic land types supply their intrinsic mana abilities.
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[ActivatedAbility::cycling(generic(3))],
    ..CardRules::EMPTY
};
