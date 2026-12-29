pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::enters(&[Instruction::return_controlled(
        SacrificeFilter {
            other: true,
            ..SacrificeFilter::ANY
        },
        Some(0),
    )])],
    ..CardRules::EMPTY
};
