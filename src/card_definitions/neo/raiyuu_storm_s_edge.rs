pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FIRST_STRIKE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledSubtypeAttacksAlone(&["Samurai", "Warrior"]),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::Untap(Subject::Entering),
            Instruction::If {
                guard: StepGuard::FirstCombatPhase,
                skip: 1,
            },
            Instruction::AdditionalCombat,
        ],
    }],
    ..CardRules::EMPTY
};
