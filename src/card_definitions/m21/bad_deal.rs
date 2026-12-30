pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::draw(2),
            Instruction::discard_from(PlayerSet::Opponent, AmountValue::Fixed(2)),
            Instruction::LoseLife(PlayerSet::Each, AmountValue::Fixed(2)),
        ],
    ),
    ..CardRules::EMPTY
};
