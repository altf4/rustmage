pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GrowPlayerCreatures {
            players: PlayerSet::Each,
            power: -1,
            toughness: -1,
        }],
    ),
    ..CardRules::EMPTY
};
