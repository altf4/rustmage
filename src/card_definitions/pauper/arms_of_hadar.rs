pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: false,
        }),
        &[Instruction::grow_creatures(
            CreatureSet::ControlledBy(PlayerSet::Targeted),
            -2,
            -2,
        )],
    ),
    ..CardRules::EMPTY
};
