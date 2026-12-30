pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[ActivatedAbility::tap_for_colors::<
        { colors::RED | colors::GREEN },
    >()],
    entry: EntryTapped::UnlessAtLeastTwo,
    ..CardRules::EMPTY
};
