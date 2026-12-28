pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::PreventDamageFromTargetsThisTurn { combat_only: true },
            Instruction::IfKicked { skip: 2 },
            Instruction::SelectGroup(1),
            Instruction::PreventDamageFromTargetsThisTurn { combat_only: true },
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            generic: 0,
            colored: [0, 0, 0, 0, 0, 0],
        }),
        kicked_targets: Some(TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Creature),
            TargetSpec::one(TargetRule::Grouped {
                base: &TargetRule::Creature,
                constraint: TargetGroupConstraint::OtherThanGroup(0),
            }),
        ])),
        kicker_additional_cost: Some(AdditionalCost::sacrifice(SacrificeFilter::LAND)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
