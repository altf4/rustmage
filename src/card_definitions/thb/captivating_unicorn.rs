pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::EnchantmentEntersYou,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[Instruction::Tap],
    }],
    ..CardRules::EMPTY
};
