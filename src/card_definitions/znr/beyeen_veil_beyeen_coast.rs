pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GrowPlayerCreatures {
            players: PlayerSet::Opponent,
            power: -2,
            toughness: 0,
        }],
    ),
    ..CardRules::EMPTY
};
