pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::Keyword(Keywords::FLYING),
        }),
        &[
            Instruction::DESTROY,
            Instruction::Bolster(AmountValue::Fixed(2)),
        ],
    ),
    ..CardRules::EMPTY
};
