pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Player {
                opponent_only: true,
            }),
            TargetSpec::one(TargetRule::Grouped {
                base: &object(2),
                constraint: TargetGroupConstraint::ControllerOfPlayerGroup(0),
            }),
        ]),
        &[
            Instruction::SelectGroup(1),
            Instruction::Destroy,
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
                },
            ),
            Instruction::Skip(1),
            Instruction::damage(3),
        ],
    ),
    ..CardRules::EMPTY
};
