pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::up_to(2, TargetRule::CREATURE),
            &[
                Instruction::DistributeCounters {
                    total: AmountValue::Fixed(2),
                    kind: CounterKind::PlusOne,
                },
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::TRAMPLE,
                },
            ],
        ),
        ActivatedAbility::loyalty(
            -3,
            TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::YOUR_CREATURE),
                TargetSpec::one(TargetRule::CREATURE_OR_PLANESWALKER),
            ]),
            &[Instruction::power_damage(&[0], 1)],
        ),
        ActivatedAbility::loyalty(
            -5,
            TargetPlan::NONE,
            &[Instruction::ChooseOutsideCreatureCard],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
