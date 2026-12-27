pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: one(TargetRule::Player {
            opponent_only: false,
        }),
        program: &[Instruction::Discard(PlayerSet::Targeted, 1)],
    }],
    ..CardRules::EMPTY
};
