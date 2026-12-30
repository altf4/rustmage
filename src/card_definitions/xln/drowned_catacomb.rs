pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessControlsEitherSubtype("Island", "Swamp"),
    activated: &[ActivatedAbility::tap_for_colors::<
        { colors::BLUE | colors::BLACK },
    >()],
    ..CardRules::EMPTY
};
