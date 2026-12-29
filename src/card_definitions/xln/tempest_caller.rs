pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Player {
            opponent_only: true,
        })),
        program: &[Instruction::affect_group(
            BattlefieldGroup::ControlledBy {
                players: PlayerSet::Targeted,
                kinds: 1,
            },
            BattlefieldGroupEffect::Tap,
        )],
    }],
    ..CardRules::EMPTY
};
