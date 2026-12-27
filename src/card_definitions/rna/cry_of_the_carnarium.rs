// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::GrowPlayerCreatures {
                players: PlayerSet::Each,
                power: -2,
                toughness: -2,
            },
            Instruction::ExileCreatureCardsFromBattlefieldThisTurn,
            Instruction::ExileAllCreatureDeathsThisTurn,
        ],
    ),
    ..CardRules::EMPTY
};
