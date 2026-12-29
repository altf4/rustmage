pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::return_controlled(
            SacrificeFilter {
                other: true,
                ..SacrificeFilter::ANY
            },
            None,
        )],
    }],
    ..CardRules::EMPTY
};
