pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GrowPlayerCreatures {
            players: PlayerSet::Opponent,
            power: -1,
            toughness: -1,
        }],
    ),
    ..CardRules::EMPTY
};
