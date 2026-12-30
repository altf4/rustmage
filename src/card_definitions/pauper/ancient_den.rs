pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[ActivatedAbility::TAP_WHITE],
    ..CardRules::EMPTY
};
