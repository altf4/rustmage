pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Take Down deals 4 damage to target creature with flying.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: &TargetPredicate::Keyword(Keywords::FLYING),
            }),
            program: &[Instruction::Damage(4)],
        },
        SpellMode {
            text: "Take Down deals 1 damage to each creature with flying.",
            targets: TargetPlan::NONE,
            program: &[Instruction::DamageCreaturesWithKeyword {
                keyword: Keywords::FLYING,
                amount: AmountValue::Fixed(1),
            }],
        },
    ]),
    ..CardRules::EMPTY
};
