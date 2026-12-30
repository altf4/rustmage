pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::tap_for_colors::<
        { colors::WHITE | colors::BLUE | colors::GREEN },
    >()],
    ..CardRules::EMPTY
};
