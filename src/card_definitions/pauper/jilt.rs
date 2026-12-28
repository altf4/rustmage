pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::ReturnToHand,
            Instruction::IfKicked { skip: 2 },
            Instruction::SelectGroup(1),
            Instruction::Damage(2),
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            generic: 1,
            colored: [0, 0, 0, 1, 0, 0],
        }),
        kicked_targets: Some(TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Creature),
            TargetSpec::one(TargetRule::Grouped {
                base: &TargetRule::Creature,
                constraint: TargetGroupConstraint::OtherThanGroup(0),
            }),
        ])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
