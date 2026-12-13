pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ProhibitPlayersCastingThisTurn(PlayerSet::Opponent),
            Instruction::ProhibitPlaneswalkerLoyaltyThisTurn(PlayerSet::Opponent),
            Instruction::ExileResolvingSpell,
        ],
    ),
    ..CardRules::EMPTY
};
