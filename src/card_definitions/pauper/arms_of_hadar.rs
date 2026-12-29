pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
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
