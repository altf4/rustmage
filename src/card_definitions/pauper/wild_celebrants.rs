pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::ARTIFACT),
        program: &[Instruction::may(1), Instruction::DESTROY],
    }],
    ..CardRules::EMPTY
};
