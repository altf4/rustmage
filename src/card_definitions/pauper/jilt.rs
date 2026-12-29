pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::RETURN_TO_HAND,
            Instruction::IfKicked { skip: 2 },
            Instruction::SelectGroup(1),
            Instruction::damage(2),
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            generic: 1,
            colored: [0, 0, 0, 1, 0, 0],
        }),
        kicked_targets: Some(TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::CREATURE),
            TargetSpec::one(TargetRule::Grouped {
                base: &TargetRule::CREATURE,
                constraint: TargetGroupConstraint::OtherThanGroup(0),
            }),
        ])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
