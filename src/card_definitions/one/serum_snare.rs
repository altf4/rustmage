pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::NONLAND_PERMANENT),
        &[
            Instruction::IfTargetManaValueAtMost {
                maximum: AmountValue::Fixed(3),
                skip: 3,
            },
            Instruction::RETURN_TO_HAND,
            Instruction::Proliferate(AmountValue::Fixed(1)),
            Instruction::Skip(1),
            Instruction::RETURN_TO_HAND,
        ],
    ),
    ..CardRules::EMPTY
};
