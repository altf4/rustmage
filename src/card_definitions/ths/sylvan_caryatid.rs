pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    keywords: Keywords::DEFENDER.union(Keywords::HEXPROOF),
    activated: &[ActivatedAbility::TAP_ANY_COLOR],
    ..CardRules::EMPTY
};
