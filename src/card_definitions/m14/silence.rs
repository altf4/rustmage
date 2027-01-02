pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ProhibitPlayersCastingThisTurn(
            PlayerSet::Opponent,
        )],
    ),
    ..CardRules::EMPTY
};
