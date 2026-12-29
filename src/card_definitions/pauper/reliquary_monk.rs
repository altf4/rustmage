pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: one(object(16 | 32)),
        program: &[Instruction::DESTROY],
    }],
    ..CardRules::EMPTY
};
