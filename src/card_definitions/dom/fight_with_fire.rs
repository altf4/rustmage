pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::IfKicked { skip: 3 },
            Instruction::SelectGroup(1),
            Instruction::DamageDivided {
                total: AmountValue::Fixed(10),
                remember_creatures: false,
            },
            Instruction::Skip(1),
            Instruction::damage(5),
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            colored: [0, 0, 0, 1, 0, 0],
            generic: 5,
        }),
        kicked_targets: Some(TargetPlan::Groups(&[
            TargetSpec::NONE,
            TargetSpec {
                max: 10,
                ..TargetSpec::one(TargetRule::Any)
            },
        ])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
