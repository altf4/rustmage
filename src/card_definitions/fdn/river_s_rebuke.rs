pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[Instruction::ReturnBattlefield {
            filters: &[BattlefieldFilter::NONLAND],
            attacking: false,
            players: Some(PlayerSet::Targeted),
        }],
    ),
    ..CardRules::EMPTY
};
