pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::PROWESS],
    keywords: Keywords::FLASH,
    ..CardRules::EMPTY
};
