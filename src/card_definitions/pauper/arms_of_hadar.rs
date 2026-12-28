pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: false,
        }),
        &[Instruction::GrowPlayerCreatures {
            players: PlayerSet::Targeted,
            power: -2,
            toughness: -2,
        }],
    ),
    ..CardRules::EMPTY
};
