pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfLeaves,
        &[Instruction::sacrifice(
            PlayerSet::Controller,
            SacrificeFilter::LAND,
            1,
        )],
    )],
    ..CardRules::EMPTY
};
