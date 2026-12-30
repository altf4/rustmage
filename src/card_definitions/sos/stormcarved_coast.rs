pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[ActivatedAbility::tap_for_colors::<
        { colors::BLUE | colors::RED },
    >()],
    entry: EntryTapped::UnlessAtLeastTwo,
    ..CardRules::EMPTY
};
