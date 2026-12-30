pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::draw(3),
            Instruction::lose_life(3),
            Instruction::LoseLife(PlayerSet::OpponentPoisonAtLeast(3), AmountValue::Fixed(3)),
        ],
    ),
    ..CardRules::EMPTY
};
