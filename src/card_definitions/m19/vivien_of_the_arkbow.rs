pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            2,
            TargetPlan::up_to(1, TargetRule::CREATURE),
            &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::PlusOne,
                2,
            )],
        ),
        ActivatedAbility::loyalty(
            -3,
            TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::YOUR_CREATURE),
                TargetSpec::one(TargetRule::OPPOSING_CREATURE),
            ]),
            &[Instruction::power_damage(&[0], 1)],
        ),
        ActivatedAbility::loyalty(
            -9,
            TargetPlan::NONE,
            &[Instruction::affect_group(
                BattlefieldGroup::YOUR_CREATURES,
                BattlefieldGroupEffect::Modify {
                    power: 4,
                    toughness: 4,
                    amount: AmountValue::Fixed(1),
                    keywords: Keywords::TRAMPLE,
                },
            )],
        ),
    ],
    ..CardRules::EMPTY
};
