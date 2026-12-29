pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 5),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(
                StatValue::ControlledCreaturesWithToughnessGreaterThanPower,
                3,
            ),
            event: &TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        },
        &[Instruction::TransformSource],
    )],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
