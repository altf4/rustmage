pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[ActivatedAbility::tap_for_colors::<
        { colors::WHITE | colors::BLACK | colors::GREEN },
    >()],
    entry: EntryTapped::Always,
    ..CardRules::EMPTY
};
