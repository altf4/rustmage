const LOYALTY: ActivatedAbility = ActivatedAbility {
    sorcery: true,
    ..ActivatedAbility::untargeted(ActivationCost::ZERO, &[])
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::loyalty(1),
            targets: TargetPlan::up_to(1, TargetRule::CREATURE),
            program: &[Instruction::TargetStatsUntilNextTurn {
                power: -5,
                toughness: 0,
            }],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-3),
            targets: TargetPlan::up_to(2, TargetRule::CREATURE),
            program: &[Instruction::RETURN_TO_HAND],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-7),

            program: &[Instruction::grow_group(
                BattlefieldGroup::Creatures(&[CreatureFilter {
                    keyword: Keywords::FLYING,
                    ..CreatureFilter::YOURS
                }]),
                5,
                5,
            )],
            ..LOYALTY
        },
    ],
    ..CardRules::EMPTY
};
