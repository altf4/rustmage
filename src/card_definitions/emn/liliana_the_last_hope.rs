pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::up_to(1, TargetRule::CREATURE),
            &[Instruction::TargetStatsUntilNextTurn {
                power: -2,
                toughness: -1,
            }],
        ),
        ActivatedAbility::loyalty(
            -2,
            TargetPlan::NONE,
            &[
                Instruction::mill(PlayerSet::Controller, 2),
                Instruction::may_return_from_graveyard(CREATURE_KIND),
            ],
        ),
        ActivatedAbility::loyalty(
            -7,
            TargetPlan::NONE,
            &[Instruction::CreateEmblems {
                players: PlayerSet::Controller,
                factory: Card::from_catalogue_id(18021),
            }],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
