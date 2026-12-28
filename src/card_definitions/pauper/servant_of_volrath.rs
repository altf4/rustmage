pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfLeaves,
        targets: TargetPlan::NONE,
        program: &[Instruction::sacrifice(
            PlayerSet::Controller,
            SacrificeFilter::CREATURE,
            1,
        )],
    }],
    ..CardRules::EMPTY
};
