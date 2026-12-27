pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GrowPlayerCreatures {
            players: PlayerSet::Controller,
            power: 0,
            toughness: 4,
        }],
    ),
    ..CardRules::EMPTY
};
