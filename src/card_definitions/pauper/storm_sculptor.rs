pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::CANT_BE_BLOCKED,
    triggers: &[TriggeredAbility::enters(&[Instruction::return_controlled(
        SacrificeFilter::CREATURE,
        None,
    )])],
    ..CardRules::EMPTY
};
