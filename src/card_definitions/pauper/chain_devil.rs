pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    triggers: &[TriggeredAbility::enters(&[Instruction::sacrifice(
        PlayerSet::Each,
        SacrificeFilter {
            tokens: Some(false),
            ..SacrificeFilter::CREATURE
        },
        1,
    )])],
    ..CardRules::EMPTY
};
