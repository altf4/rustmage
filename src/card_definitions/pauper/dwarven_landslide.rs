pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(2)),
        &[
            Instruction::DESTROY,
            Instruction::IfKicked { skip: 2 },
            Instruction::SelectGroup(1),
            Instruction::DESTROY,
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            generic: 2,
            colored: [0, 0, 0, 1, 0, 0],
        }),
        kicked_targets: Some(TargetPlan::Groups(&[
            TargetSpec::one(object(2)),
            TargetSpec::one(TargetRule::Grouped {
                base: &object(2),
                constraint: TargetGroupConstraint::OtherThanGroup(0),
            }),
        ])),
        kicker_additional_cost: Some(AdditionalCost::sacrifice(SacrificeFilter::LAND)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
