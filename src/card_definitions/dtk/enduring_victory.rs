pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::AttackingOrBlocking,
        }),
        &[
            Instruction::DESTROY,
            Instruction::Bolster(AmountValue::Fixed(1)),
        ],
    ),
    ..CardRules::EMPTY
};
