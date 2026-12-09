pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            object(16 | 32),
            TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: &TargetPredicate::Keyword(Keywords::FLYING),
            },
        ])),
        &[
            Instruction::IfTargetManaValueAtMost {
                maximum: 3,
                skip: 3,
            },
            Instruction::Destroy,
            Instruction::Proliferate(AmountValue::Fixed(1)),
            Instruction::Skip(1),
            Instruction::Destroy,
        ],
    ),
    ..CardRules::EMPTY
};
