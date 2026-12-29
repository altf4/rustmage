// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::PermanentLeftBattlefieldThisTurn,
            event: &TriggerCondition::SelfEnters,
        },
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[Instruction::grow(Subject::Targets, -3, -3)],
    }],
    ..CardRules::EMPTY
};
