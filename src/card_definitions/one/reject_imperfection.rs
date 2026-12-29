pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[
            Instruction::IfTargetSpellManaValueAtMost {
                maximum: 3,
                skip: 3,
            },
            Instruction::Counter,
            Instruction::Proliferate(AmountValue::Fixed(1)),
            Instruction::Skip(1),
            Instruction::Counter,
        ],
    ),
    ..CardRules::EMPTY
};
