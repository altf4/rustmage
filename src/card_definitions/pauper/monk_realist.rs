pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(object(32)),
        program: &[Instruction::Destroy],
    }],
    ..CardRules::EMPTY
};
