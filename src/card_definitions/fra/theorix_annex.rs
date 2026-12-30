pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[ActivatedAbility::tap_for_colors::<
        { colors::BLUE | colors::BLACK },
    >()],
    entry: EntryTapped::UnlessPlaneswalker,
    ..CardRules::EMPTY
};
