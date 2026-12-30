pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessControlsEitherSubtype("Swamp", "Mountain"),
    activated: &[ActivatedAbility::tap_for_colors::<
        { colors::BLACK | colors::RED },
    >()],
    ..CardRules::EMPTY
};
