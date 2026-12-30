pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::PERMANENT),
        program: &[Instruction::AdjustEachTargetCounterKind],
    }],
    ..CardRules::EMPTY
};
