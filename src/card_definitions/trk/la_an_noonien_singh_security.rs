pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::When {
            guard: StepGuard::at_least(StatValue::ControlledTotalCreaturePower, 8),
            event: &TriggerCondition::YouAttack,
        },
        targets: one(TargetRule::CREATURE),
        program: &[Instruction::prevent_blocking(Subject::Targets)],
    }],
    ..CardRules::EMPTY
};
