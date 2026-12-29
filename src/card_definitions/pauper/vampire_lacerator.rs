pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_UPKEEP,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::If {
                guard: StepGuard::at_most(StatValue::OpponentLifeAtMost(10), 0),
                skip: 1,
            },
            Instruction::lose_life(1),
        ],
    }],
    ..CardRules::EMPTY
};
