const LOYALTY: ActivatedAbility = ActivatedAbility {
    sorcery: true,
    ..ActivatedAbility::untargeted(ActivationCost::ZERO, &[])
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::loyalty(1),
            targets: TargetPlan::up_to(2, TargetRule::CREATURE),
            program: &[
                Instruction::DistributeCounters {
                    total: AmountValue::Fixed(2),
                    kind: CounterKind::PlusOne,
                },
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::TRAMPLE,
                },
            ],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-3),
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::YOUR_CREATURE),
                TargetSpec::one(TargetRule::CREATURE_OR_PLANESWALKER),
            ]),
            program: &[Instruction::power_damage(&[0], 1)],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-5),
            program: &[Instruction::ChooseOutsideCreatureCard],
            ..LOYALTY
        },
    ],
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
