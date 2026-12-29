pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::TAP_ANY_COLOR],
    keywords: Keywords::INDESTRUCTIBLE,
    ..CardRules::EMPTY
};
