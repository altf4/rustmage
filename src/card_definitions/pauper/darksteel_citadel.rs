pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    keywords: Keywords::INDESTRUCTIBLE,
    activated: &[ActivatedAbility::TAP_COLORLESS],
    ..CardRules::EMPTY
};
