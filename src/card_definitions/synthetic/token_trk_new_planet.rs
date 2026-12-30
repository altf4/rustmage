// Printed Star Trek token behavior; source pinned in the paired provenance record.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[ActivatedAbility::TAP_ANY_COLOR],
    deck_limit: None,
    ..CardRules::EMPTY
};
