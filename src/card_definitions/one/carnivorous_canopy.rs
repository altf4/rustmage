pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::ARTIFACT_OR_ENCHANTMENT,
            TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::Keyword(Keywords::FLYING),
            },
        ])),
        &[
            Instruction::IfTargetManaValueAtMost {
                maximum: AmountValue::Fixed(3),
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
