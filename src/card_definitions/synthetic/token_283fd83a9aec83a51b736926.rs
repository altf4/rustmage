pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::FOOD],
    deck_limit: None,
    ..CardRules::EMPTY
};
