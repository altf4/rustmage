pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfEnters,
            guard: StepGuard::PermanentLeftBattlefieldThisTurn,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(5)],
    }],
    ..CardRules::EMPTY
};
