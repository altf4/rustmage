pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::sacrifice(
            PlayerSet::Controller,
            SacrificeFilter::CREATURE,
            1,
        )],
    }],
    ..CardRules::EMPTY
};
