pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    keywords: Keywords::DEATHTOUCH,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::TAP_ANY_COLOR,
    ],
    ..CardRules::EMPTY
};
