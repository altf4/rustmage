pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::OPPONENT),
            TargetSpec::one(TargetRule::Grouped {
                base: &TargetRule::LAND,
                constraint: TargetGroupConstraint::ControllerOfPlayerGroup(0),
            }),
        ]),
        &[
            Instruction::SelectGroup(1),
            Instruction::DESTROY,
            Instruction::SelectGroup(0),
            // An illegal player target supplies no controlled creatures.
            Instruction::IfAmountAtLeast {
                value: AmountValue::TargetPlayerCreatureCount,
                minimum: 1,
                skip: 2,
            },
            Instruction::affect_group(
                BattlefieldGroup::OPPOSING_CREATURES,
                BattlefieldGroupEffect::Damage {
                    amount: AmountValue::Fixed(1),
                    players: GroupDamagePlayers::None,
                    target_amount: 3,
                    exile_if_dies: None,
                },
            ),
            Instruction::Skip(1),
            Instruction::damage(3),
        ],
    ),
    ..CardRules::EMPTY
};
