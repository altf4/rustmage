pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_ENCHANTMENT_ENTERS,
        targets: one(TargetRule::CREATURE),
        program: &[Instruction::cannot_be_blocked(Subject::Targets)],
    }],
    ..CardRules::EMPTY
};
