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
            Instruction::grow(Subject::Targets, 1, 1),
            Instruction::SelectGroup(1),
            Instruction::grow(Subject::Targets, -1, -1),
        ],
    ),
    ..CardRules::EMPTY
};
