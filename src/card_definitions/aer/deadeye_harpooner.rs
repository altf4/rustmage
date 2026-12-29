pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfEnters,
            guard: StepGuard::PermanentLeftBattlefieldThisTurn,
        },
        targets: one(TargetRule::Object(ObjectTarget {
            kinds: 1,
            tapped: true,
            ..ObjectTarget::OPPONENTS
        })),
        program: &[Instruction::DESTROY],
    }],
    ..CardRules::EMPTY
};
