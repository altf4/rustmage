pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::EnchantmentEntersYou,
        targets: one(TargetRule::Creature),
        program: &[Instruction::grow(Subject::Targets, 1, 1)],
    }],
    ..CardRules::EMPTY
};
