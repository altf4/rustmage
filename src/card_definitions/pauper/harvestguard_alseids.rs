pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::EnchantmentEntersYou,
        targets: one(TargetRule::Creature),
        program: &[Instruction::PreventDamageToTargetsThisTurn],
    }],
    ..CardRules::EMPTY
};
