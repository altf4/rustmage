pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::CREATURE),
            TargetSpec::up_to(
                1,
                TargetRule::Grouped {
                    base: &TargetRule::CREATURE,
                    constraint: TargetGroupConstraint::OtherThanGroup(0),
                },
            ),
        ]),
        &[
            Instruction::grow(Subject::Targets, 7, 7),
            Instruction::RequireTargetBlock {
                attacker: 0,
                blocker: 1,
            },
        ],
    ),
    activated: &[ActivatedAbility::cycling(generic(2))],
    ..CardRules::EMPTY
};
