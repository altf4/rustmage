pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::enters(&[Instruction::return_controlled(
        SacrificeFilter::CREATURE,
        None,
    )])],
    ..CardRules::EMPTY
};
