pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            max: 5,
            ..TargetSpec::one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::AttackingOrBlocking,
            })
        }),
        &[Instruction::DamageDivided {
            total: AmountValue::Fixed(5),
            remember_creatures: false,
        }],
    ),
    ..CardRules::EMPTY
};
