pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::enters(&[Instruction::sacrifice(
        PlayerSet::Controller,
        SacrificeFilter::LAND,
        1,
    )])],
    ..CardRules::EMPTY
};
