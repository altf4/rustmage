pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::enters(&[Instruction::return_controlled(
        SacrificeFilter {
            other: true,
            ..SacrificeFilter::ANY
        },
        None,
    )])],
    ..CardRules::EMPTY
};
