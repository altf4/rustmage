pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::ARTIFACT_OR_ENCHANTMENT),
        &[Instruction::DESTROY],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCast,
        targets: TargetPlan::NONE,
        program: &[Instruction::Cascade],
    }],
    ..CardRules::EMPTY
};
