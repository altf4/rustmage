pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[ActivatedAbility::tap_for_colors::<
        { colors::BLUE | colors::RED | colors::GREEN },
    >()],
    entry: EntryTapped::Always,
    ..CardRules::EMPTY
};
