pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[ActivatedAbility::tap_for_colors::<
        { colors::BLUE | colors::GREEN },
    >()],
    ..CardRules::EMPTY
};
