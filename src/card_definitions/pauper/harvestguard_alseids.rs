pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_ENCHANTMENT_ENTERS,
        targets: one(TargetRule::CREATURE),
        program: &[Instruction::PreventDamageToTargetsThisTurn],
    }],
    ..CardRules::EMPTY
};
