pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GrowPlayerCreatures {
            players: PlayerSet::Each,
            power: -1,
            toughness: 0,
        }],
    ),
    ..CardRules::EMPTY
};
