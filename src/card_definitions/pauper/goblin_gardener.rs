pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: one(object(2)),
        program: &[Instruction::DESTROY],
    }],
    ..CardRules::EMPTY
};
