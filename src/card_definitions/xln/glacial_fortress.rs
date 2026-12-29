pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessControlsEitherSubtype("Plains", "Island"),
    activated: &[ActivatedAbility::tap_for_colors::<
        { colors::WHITE | colors::BLUE },
    >()],
    ..CardRules::EMPTY
};
