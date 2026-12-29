pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Player {
            opponent_only: false,
        }),
        program: &[Instruction::affect_group(
            BattlefieldGroup::ControlledBy {
                players: PlayerSet::Targeted,
                kinds: 2,
            },
            BattlefieldGroupEffect::Tap,
        )],
    }],
    ..CardRules::EMPTY
};
