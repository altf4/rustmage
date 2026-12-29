pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessControlsEitherSubtype("Plains", "Swamp"),
    activated: &[ActivatedAbility::tap_for_colors::<
        { colors::WHITE | colors::BLACK },
    >()],
    ..CardRules::EMPTY
};
