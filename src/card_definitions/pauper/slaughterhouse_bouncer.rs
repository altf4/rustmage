pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfDies,
            guard: StepGuard::at_most(StatValue::ControllerHandSize, 0),
        },
        targets: one(TargetRule::CREATURE),
        program: &[Instruction::grow(Subject::Targets, -3, -3)],
    }],
    ..CardRules::EMPTY
};
