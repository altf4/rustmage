const TOKEN_CREATURE: TargetRule = TargetRule::Filtered {
    base: &TargetRule::CREATURE,
    predicate: &TargetPredicate::Token,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::CREATURE),
            TargetSpec::up_to(
                1,
                TargetRule::Grouped {
                    base: &TOKEN_CREATURE,
                    constraint: TargetGroupConstraint::OtherThanGroup(0),
                },
            ),
        ]),
        &[Instruction::DamageByGroup { first: 6, other: 2 }],
    ),
    ..CardRules::EMPTY
};
