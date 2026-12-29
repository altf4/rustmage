pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::DEATHTOUCH,
    activated: &[ActivatedAbility::cycling(generic(2))],
    ..CardRules::EMPTY
};
