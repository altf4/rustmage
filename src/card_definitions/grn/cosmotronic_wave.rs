pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::DamagePlayerCreatures {
                players: PlayerSet::Opponent,
                amount: 1,
            },
            Instruction::ProhibitBlocksThisTurn(PlayerSet::Opponent),
        ],
    ),

    ..CardRules::EMPTY
};
