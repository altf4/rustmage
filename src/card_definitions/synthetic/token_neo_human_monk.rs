pub(in crate::cards) const RULES: CardRules = CardRules {
    deck_limit: None,
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::TAP_GREEN],
    ..CardRules::EMPTY
};
