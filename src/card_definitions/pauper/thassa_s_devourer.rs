pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 6),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::EnchantmentEntersYou,
        targets: one(TargetRule::Player {
            opponent_only: false,
        }),
        program: &[Instruction::Mill(PlayerSet::Targeted, MillAmount::Fixed(2))],
    }],
    ..CardRules::EMPTY
};
