pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::Mill(PlayerSet::Opponent, MillAmount::Fixed(2)),
            Instruction::Scry(2),
        ],
    }],
    ..CardRules::EMPTY
};
