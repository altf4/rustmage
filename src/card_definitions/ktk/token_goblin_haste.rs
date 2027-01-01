// Goblinslide creates the haste variant of the shared Goblin token printing.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    deck_limit: None,
    keywords: Keywords::HASTE,
    ..CardRules::EMPTY
};
