pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::If {
                guard: StepGuard::Expression {
                    value: StatValue::OpponentPoisonCounters,
                    minimum: None,
                    maximum: Some(2),
                },
                skip: 1,
            },
            Instruction::sacrifice(PlayerSet::Controller, SacrificeFilter::CREATURE, 1),
        ],
    }],
    ..CardRules::EMPTY
};
