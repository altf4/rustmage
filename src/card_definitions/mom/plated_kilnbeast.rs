// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 5),
    deck_limit: None,
    keywords: Keywords::MENACE,
    ..CardRules::EMPTY
};
