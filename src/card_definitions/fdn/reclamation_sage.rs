pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::ARTIFACT_OR_ENCHANTMENT),
        program: &[Instruction::may(1), Instruction::DESTROY],
    }],
    ..CardRules::EMPTY
};
