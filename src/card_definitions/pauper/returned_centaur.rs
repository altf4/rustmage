pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Player {
            opponent_only: false,
        }),
        program: &[Instruction::Mill(PlayerSet::Targeted, MillAmount::Fixed(4))],
    }],
    ..CardRules::EMPTY
};
