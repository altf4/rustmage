pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::TAP_TWO_COLORLESS],
    ..CardRules::EMPTY
};
