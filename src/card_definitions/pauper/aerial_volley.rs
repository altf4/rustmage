pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: &TargetPredicate::Keyword(Keywords::FLYING),
            },
            min: 1,
            max: 3,
        }),
        &[Instruction::DamageDivided { total: 3 }],
    ),
    ..CardRules::EMPTY
};
