pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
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
        kicker_cost: Some(ManaCost::with_symbols(5, &[ChoiceColor::Red])),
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
