pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::up_to(1, TargetRule::CREATURE),
            &[Instruction::TargetStatsUntilNextTurn {
                power: -5,
                toughness: 0,
            }],
        ),
        ActivatedAbility::loyalty(
            -3,
            TargetPlan::up_to(2, TargetRule::CREATURE),
            &[Instruction::RETURN_TO_HAND],
        ),
        ActivatedAbility::loyalty(
            -7,
            TargetPlan::NONE,
            &[Instruction::grow_group(
                BattlefieldGroup::Creatures(&[CreatureFilter {
                    keyword: Keywords::FLYING,
                    ..CreatureFilter::YOURS
                }]),
                5,
                5,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
