// The underlying card is held privately while these characteristics apply.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    ..CardRules::EMPTY
};
