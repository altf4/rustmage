// Heartwood is a red-green artifact token with two tap mana abilities.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    deck_limit: None,
    activated: &[ActivatedAbility::TAP_RED, ActivatedAbility::TAP_GREEN],
    ..CardRules::EMPTY
};
