const PROWESS: TriggeredAbility = TriggeredAbility::PROWESS;
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[PROWESS, TriggeredAbility::ward_life::<2>()],
    ..CardRules::EMPTY
};
