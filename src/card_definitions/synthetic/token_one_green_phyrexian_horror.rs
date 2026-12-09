// Nissa sets both copiable stats when the token is created.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    ..CardRules::EMPTY
};
