pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessRevealEitherSubtype("Forest", "Island"),
    activated: &[ActivatedAbility::tap_for_colors::<
        { colors::BLUE | colors::GREEN },
    >()],
    ..CardRules::EMPTY
};
