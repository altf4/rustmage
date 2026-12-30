pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_ENCHANTMENT_ENTERS,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[Instruction::Tap(Subject::Targets)],
    }],
    ..CardRules::EMPTY
};
