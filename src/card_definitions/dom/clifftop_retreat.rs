pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessControlsEitherSubtype("Mountain", "Plains"),
    activated: &[ActivatedAbility::tap_for_colors::<
        { colors::WHITE | colors::RED },
    >()],
    ..CardRules::EMPTY
};
