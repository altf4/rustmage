pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessControlsEitherSubtype("Mountain", "Forest"),
    activated: &[ActivatedAbility::tap_for_colors::<
        { colors::RED | colors::GREEN },
    >()],
    ..CardRules::EMPTY
};
