// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec {
                rule: TargetRule::creature_you_control(),
                min: 0,
                max: 2,
            },
            TargetSpec::one(TargetRule::Grouped {
                base: &TargetRule::Union(&[
                    object(1 | 64),
                    TargetRule::Filtered {
                        base: &object(0),
                        predicate: &TargetPredicate::Kinds(256),
                    },
                ]),
                constraint: TargetGroupConstraint::OtherThanGroup(0),
            }),
        ]),
        &[
            Instruction::SelectGroup(0),
            Instruction::grow(Subject::Targets, 1, 0),
            Instruction::power_damage(&[0], 1),
        ],
    ),
    ..CardRules::EMPTY
};
