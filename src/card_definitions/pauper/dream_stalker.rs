pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 5),
    triggers: &[TriggeredAbility::enters(&[Instruction::return_controlled(
        SacrificeFilter::ANY,
        None,
    )])],
    ..CardRules::EMPTY
};
