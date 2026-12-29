pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(object(0)),
        program: &[Instruction::AdjustEachTargetCounterKind],
    }],
    ..CardRules::EMPTY
};
