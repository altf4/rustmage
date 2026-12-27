pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::GrowPlayerCreatures {
                players: PlayerSet::Controller,
                power: 1,
                toughness: 3,
            },
            Instruction::UntapPlayerCreatures(PlayerSet::Controller),
        ],
    ),
    ..CardRules::EMPTY
};
