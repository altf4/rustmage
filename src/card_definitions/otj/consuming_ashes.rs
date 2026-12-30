pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::IfTargetManaValueAtMost {
                maximum: AmountValue::Fixed(3),
                skip: 3,
            },
            Instruction::EXILE,
            Instruction::surveil(2),
            Instruction::Skip(1),
            Instruction::EXILE,
        ],
    ),
    ..CardRules::EMPTY
};
