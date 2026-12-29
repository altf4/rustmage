pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(object(16)),
        program: &[Instruction::may(1), Instruction::Destroy],
    }],
    ..CardRules::EMPTY
};
