pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GrowPlayerCreatures {
            players: PlayerSet::Controller,
            power: 2,
            toughness: 1,
        }],
    ),
    ..CardRules::EMPTY
};
