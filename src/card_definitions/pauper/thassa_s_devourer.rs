pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 6),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_ENCHANTMENT_ENTERS,
        targets: one(TargetRule::PLAYER),
        program: &[Instruction::mill(PlayerSet::Targeted, 2)],
    }],
    ..CardRules::EMPTY
};
