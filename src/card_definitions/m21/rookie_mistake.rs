pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::CREATURE),
            TargetSpec::one(TargetRule::Grouped {
                base: &TargetRule::CREATURE,
                constraint: TargetGroupConstraint::OtherThanGroup(0),
            }),
        ]),
        &[
            Instruction::grow(Subject::Targets, 0, 2),
            Instruction::SelectGroup(1),
            Instruction::grow(Subject::Targets, -2, 0),
        ],
    ),
    ..CardRules::EMPTY
};
