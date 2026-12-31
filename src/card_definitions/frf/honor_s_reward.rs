pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::gain_life(4),
            Instruction::Bolster(AmountValue::Fixed(2)),
        ],
    ),
    ..CardRules::EMPTY
};
