pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::up_to(1, TargetRule::CREATURE),
            &[
                Instruction::TargetStatsUntilNextTurn {
                    power: -3,
                    toughness: 0,
                },
                Instruction::PreventTargetActivationsUntilNextTurn,
            ],
        ),
        ActivatedAbility::loyalty(
            -1,
            TargetPlan::NONE,
            &[Instruction::gain_life(2), Instruction::draw(1)],
        ),
        ActivatedAbility::loyalty(
            -7,
            TargetPlan::NONE,
            &[Instruction::CreateEmblem(Card::from_catalogue_id(17853))],
        ),
    ],
    ..CardRules::EMPTY
};
