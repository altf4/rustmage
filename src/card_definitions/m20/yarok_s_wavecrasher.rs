pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::enters(&[Instruction::return_controlled(
        SacrificeFilter::OTHER_CREATURE,
        None,
    )])],
    ..CardRules::EMPTY
};
