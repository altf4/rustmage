pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Single(TargetSpec {
            rule: object(16 | 32),
            min: 0,
            max: 1,
        }),
        program: &[Instruction::Destroy],
    }],
    ..CardRules::EMPTY
};
