pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[TriggeredAbility::enters(&[Instruction::sacrifice(
        PlayerSet::Each,
        SacrificeFilter::CREATURE,
        2,
    )])],
    ..CardRules::EMPTY
};
