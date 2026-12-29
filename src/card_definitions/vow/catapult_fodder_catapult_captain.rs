pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::Threshold {
                value: StepValue::ControlledCreaturesWithToughnessGreaterThanPower,
                minimum: Some(3),
                maximum: None,
            },
            event: &TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::TransformSource],
    }],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
