pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_ENCHANTMENT_ENTERS,
        targets: one(TargetRule::PLAYER),
        program: &[Instruction::Mill(PlayerSet::Targeted, MillAmount::Fixed(2))],
    }],
    ..CardRules::EMPTY
};
