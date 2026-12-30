pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::tap_for_colors::<
        { colors::BLUE | colors::BLACK | colors::RED },
    >()],
    ..CardRules::EMPTY
};
