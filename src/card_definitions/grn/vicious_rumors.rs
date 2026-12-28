pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::damage_players(PlayerSet::Opponent, 1),
            Instruction::Discard(PlayerSet::Opponent, AmountValue::Fixed(1)),
            Instruction::Mill(PlayerSet::Opponent, MillAmount::Fixed(1)),
            Instruction::gain_life(1),
        ],
    ),
    ..CardRules::EMPTY
};
