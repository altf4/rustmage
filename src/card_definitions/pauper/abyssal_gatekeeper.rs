pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::dies(&[Instruction::sacrifice(
        PlayerSet::Each,
        SacrificeFilter::CREATURE,
        1,
    )])],
    ..CardRules::EMPTY
};
