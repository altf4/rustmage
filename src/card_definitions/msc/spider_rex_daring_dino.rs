pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[TriggeredAbility::ward::<2>()],
    keywords: Keywords::REACH.union(Keywords::TRAMPLE),
    ..CardRules::EMPTY
};
