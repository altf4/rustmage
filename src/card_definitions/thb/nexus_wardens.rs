pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    keywords: Keywords::REACH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_ENCHANTMENT_ENTERS,
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(2)],
    }],
    ..CardRules::EMPTY
};
