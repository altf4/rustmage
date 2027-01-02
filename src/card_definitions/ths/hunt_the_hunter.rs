pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Filtered {
                base: &TargetRule::YOUR_CREATURE,
                predicate: &TargetPredicate::Colors(colors::GREEN),
            }),
            TargetSpec::one(TargetRule::Filtered {
                base: &TargetRule::OPPOSING_CREATURE,
                predicate: &TargetPredicate::Colors(colors::GREEN),
            }),
        ]),
        &[
            Instruction::grow(Subject::Targets, 2, 2),
            Instruction::Fight {
                source: 0,
                recipient: 1,
            },
        ],
    ),
    ..CardRules::EMPTY
};
