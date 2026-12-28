// Complete pinned 0/4 colorless Wall creature token recipe with defender.
pub(in crate::cards) const RULES: CardRules = CardRules {
    deck_limit: None,
    effect: Effect::Creature(0, 4),
    keywords: Keywords::DEFENDER,
    ..CardRules::EMPTY
};
