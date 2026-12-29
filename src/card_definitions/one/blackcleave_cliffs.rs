pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessAtMostTwo,
    activated: &[ActivatedAbility::tap_for_colors::<
        { colors::BLACK | colors::RED },
    >()],
    ..CardRules::EMPTY
};
