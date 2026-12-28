pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(4)),
            Instruction::gain_life(4),
        ],
    ),
    ..CardRules::EMPTY
};
