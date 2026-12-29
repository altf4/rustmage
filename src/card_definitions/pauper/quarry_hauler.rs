pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(object(0)),
        program: &[Instruction::AdjustEachTargetCounterKind],
    }],
    ..CardRules::EMPTY
};
