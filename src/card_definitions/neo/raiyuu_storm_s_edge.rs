pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FIRST_STRIKE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledSubtypeAttacksAlone(&["Samurai", "Warrior"]),
        &[
            Instruction::Untap(Subject::Entering),
            Instruction::If {
                guard: StepGuard::FirstCombatPhase,
                skip: 1,
            },
            Instruction::AdditionalCombat,
        ],
    )],
    ..CardRules::EMPTY
};
