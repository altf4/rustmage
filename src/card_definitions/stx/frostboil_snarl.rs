pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessRevealEitherSubtype("Island", "Mountain"),
    activated: &[ActivatedAbility::tap_for_colors::<
        { colors::BLUE | colors::RED },
    >()],
    ..CardRules::EMPTY
};
