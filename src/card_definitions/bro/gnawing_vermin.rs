pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::PLAYER),
            program: &[Instruction::Mill(PlayerSet::Targeted, MillAmount::Fixed(2))],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: one(TargetRule::OPPOSING_CREATURE),
            program: &[Instruction::grow(Subject::Targets, -1, -1)],
        },
    ],
    ..CardRules::EMPTY
};
