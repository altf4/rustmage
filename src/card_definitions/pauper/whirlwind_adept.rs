pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    keywords: Keywords::HEXPROOF,
    triggers: &[TriggeredAbility::PROWESS],
    ..CardRules::EMPTY
};
