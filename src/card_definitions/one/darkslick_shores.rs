pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessAtMostTwo,
    activated: &[ActivatedAbility::tap_for_colors::<
        { colors::BLUE | colors::BLACK },
    >()],
    ..CardRules::EMPTY
};
