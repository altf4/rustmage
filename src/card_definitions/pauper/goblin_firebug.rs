pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfLeaves,
        targets: TargetPlan::NONE,
        program: &[Instruction::sacrifice(
            PlayerSet::Controller,
            SacrificeFilter::LAND,
            1,
        )],
    }],
    ..CardRules::EMPTY
};
