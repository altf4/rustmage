pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(1, object(16 | 32)),
        program: &[Instruction::Destroy],
    }],
    ..CardRules::EMPTY
};
