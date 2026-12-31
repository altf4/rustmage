pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility::enters(&[Instruction::sacrifice(
        PlayerSet::Each,
        SacrificeFilter::CREATURE,
        1,
    )])],
    ..CardRules::EMPTY
};
