pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: one(TargetRule::PLAYER),
        program: &[Instruction::Mill(PlayerSet::Targeted, MillAmount::Fixed(5))],
    }],
    ..CardRules::EMPTY
};
