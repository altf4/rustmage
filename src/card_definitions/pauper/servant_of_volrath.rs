pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfLeaves,
        &[Instruction::sacrifice(
            PlayerSet::Controller,
            SacrificeFilter::CREATURE,
            1,
        )],
    )],
    ..CardRules::EMPTY
};
