pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility::enters(&[Instruction::return_controlled(
        SacrificeFilter {
            nonland: true,
            ..SacrificeFilter::ANY
        },
        None,
    )])],
    ..CardRules::EMPTY
};
