pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
            guard: StepGuard::Expression {
                value: StatValue::DistinctControlledCreaturePowers,
                minimum: Some(3),
                maximum: None,
            },
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ProhibitBlockerPowerAtMost {
            subject: Subject::Source,
            maximum: 2,
        }],
    }],
    ..CardRules::EMPTY
};
