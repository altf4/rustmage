pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[
            Instruction::If {
                guard: StepGuard::GainedLife,
                skip: 1,
            },
            Instruction::grow(Subject::Targets, -4, -4),
        ],
    }],
    ..CardRules::EMPTY
};
