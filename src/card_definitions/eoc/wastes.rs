pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[ActivatedAbility::TAP_COLORLESS],
    deck_limit: None,
    ..CardRules::EMPTY
};
