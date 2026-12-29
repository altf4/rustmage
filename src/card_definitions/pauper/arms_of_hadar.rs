pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[Instruction::grow_group(
            BattlefieldGroup::TARGET_PLAYERS_CREATURES,
            -2,
            -2,
        )],
    ),
    ..CardRules::EMPTY
};
