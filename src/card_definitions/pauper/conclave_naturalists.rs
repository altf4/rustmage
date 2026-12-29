pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(object(16 | 32)),
        program: &[Instruction::May { skip: 1 }, Instruction::Destroy],
    }],
    ..CardRules::EMPTY
};
