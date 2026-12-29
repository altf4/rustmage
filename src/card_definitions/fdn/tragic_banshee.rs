// Direct typed behavior from the paired complete Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[
            Instruction::If {
                guard: StepGuard::CreatureDied,
                skip: 2,
            },
            Instruction::grow(Subject::Targets, -13, -13),
            Instruction::Skip(1),
            Instruction::grow(Subject::Targets, -1, -1),
        ],
    }],
    ..CardRules::EMPTY
};
