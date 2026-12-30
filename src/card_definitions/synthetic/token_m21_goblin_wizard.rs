pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::PROWESS],
    deck_limit: None,
    ..CardRules::EMPTY
};
