pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            object(16 | 32),
            TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::Keyword(Keywords::FLYING),
            },
        ])),
        &[
            Instruction::IfTargetManaValueAtMost {
                maximum: 3,
                skip: 3,
            },
            Instruction::DESTROY,
            Instruction::Proliferate(AmountValue::Fixed(1)),
            Instruction::Skip(1),
            Instruction::DESTROY,
        ],
    ),
    ..CardRules::EMPTY
};
