pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::opposing_permanent(
            ARTIFACT_KIND | ENCHANTMENT_KIND,
        )),
        program: &[Instruction::DESTROY],
    }],
    ..CardRules::EMPTY
};
