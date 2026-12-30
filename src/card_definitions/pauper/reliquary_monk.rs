pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: one(TargetRule::ARTIFACT_OR_ENCHANTMENT),
        program: &[Instruction::DESTROY],
    }],
    ..CardRules::EMPTY
};
