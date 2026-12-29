pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: one(TargetRule::LAND),
        program: &[Instruction::DESTROY],
    }],
    ..CardRules::EMPTY
};
