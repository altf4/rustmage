pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::tap_for_colors::<
        { colors::BLUE | colors::BLACK | colors::GREEN },
    >()],
    ..CardRules::EMPTY
};
