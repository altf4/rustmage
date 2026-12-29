pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::Expression {
                value: StatValue::ControlledCreaturePowerAtLeast {
                    minimum: 4,
                    other: false,
                },
                minimum: Some(1),
                maximum: None,
            },
            event: &TriggerCondition::YOUR_END_STEP,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ExileTopPlayUntilSourceExilesAnother],
    }],
    ..CardRules::EMPTY
};
