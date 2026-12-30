const PROWESS: TriggeredAbility = TriggeredAbility::PROWESS;
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    keywords: Keywords::HASTE,
    triggers: &[PROWESS],
    ..CardRules::EMPTY
};
