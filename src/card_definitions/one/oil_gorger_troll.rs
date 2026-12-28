pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::gain_life(3),
            Instruction::If {
                guard: StepGuard::Expression {
                    value: StatValue::ControlledPermanentsWithCounter(CounterKind::Oil),
                    minimum: Some(1),
                    maximum: None,
                },
                skip: 1,
            },
            Instruction::draw(1),
        ],
    }],
    ..CardRules::EMPTY
};
