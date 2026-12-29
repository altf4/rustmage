pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::Attacked,
            event: &TriggerCondition::SelfEnters,
        },
        targets: one(TargetRule::Any),
        program: &[Instruction::damage(2)],
    }],
    ..CardRules::EMPTY
};
