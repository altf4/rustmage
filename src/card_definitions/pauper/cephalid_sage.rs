pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::When {
            event: &TriggerCondition::SelfEnters,
            guard: StepGuard::Expression {
                value: StatValue::GraveyardCards,
                minimum: Some(7),
                maximum: None,
            },
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::Draw(PlayerSet::Controller, 3),
            Instruction::Discard(PlayerSet::Controller, 2),
        ],
    }],
    ..CardRules::EMPTY
};
