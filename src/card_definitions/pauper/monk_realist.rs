pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::ENCHANTMENT),
        program: &[Instruction::DESTROY],
    }],
    ..CardRules::EMPTY
};
