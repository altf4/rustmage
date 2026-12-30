pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessRevealEitherSubtype("Forest", "Plains"),
    activated: &[ActivatedAbility::tap_for_colors::<
        { colors::GREEN | colors::WHITE },
    >()],
    ..CardRules::EMPTY
};
