pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::gain_life(2),
            Instruction::Mill(PlayerSet::Controller, MillAmount::Fixed(2)),
        ],
    }],
    ..CardRules::EMPTY
};
