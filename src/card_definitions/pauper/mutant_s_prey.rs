pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Filtered {
                base: &TargetRule::YOUR_CREATURE,
                predicate: &TargetPredicate::HasCounter(CounterKind::PlusOne),
            }),
            TargetSpec::one(TargetRule::OPPOSING_CREATURE),
        ]),
        &[Instruction::Fight {
            source: 0,
            recipient: 1,
        }],
    ),
    ..CardRules::EMPTY
};
