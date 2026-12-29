pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[ActivatedAbility::TAP_GREEN],
    keywords: Keywords::DEATHTOUCH,
    ..CardRules::EMPTY
};
