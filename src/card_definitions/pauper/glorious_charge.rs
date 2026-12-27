pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ModifyPlayerCreatures {
            players: PlayerSet::Controller,
            power: 1,
            toughness: 1,
            keywords: Keywords::NONE,
        }],
    ),
    ..CardRules::EMPTY
};
