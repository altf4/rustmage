pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: false,
        }),
        &[Instruction::grow_group(
            BattlefieldGroup::ControlledBy {
                players: PlayerSet::Targeted,
                kinds: 1,
            },
            -2,
            -2,
        )],
    ),
    ..CardRules::EMPTY
};
