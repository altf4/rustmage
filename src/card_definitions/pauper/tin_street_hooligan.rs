pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersManaSpent {
            color: 4,
            minimum: 1,
        },
        targets: one(object(16)),
        program: &[Instruction::DESTROY],
    }],
    ..CardRules::EMPTY
};
