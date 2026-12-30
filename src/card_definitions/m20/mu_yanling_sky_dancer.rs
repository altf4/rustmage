pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 2,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            2,
            TargetPlan::up_to(1, TargetRule::CREATURE),
            &[
                Instruction::TargetStatsUntilNextTurn {
                    power: -2,
                    toughness: 0,
                },
                Instruction::RemoveKeywordsUntilNextTurn {
                    subject: Subject::Targets,
                    keywords: Keywords::FLYING,
                },
            ],
        ),
        ActivatedAbility::loyalty(
            -3,
            TargetPlan::NONE,
            &[Instruction::create_tokens(
                Card::from_catalogue_id(10914),
                1,
            )],
        ),
        ActivatedAbility::loyalty(
            -8,
            TargetPlan::NONE,
            &[Instruction::CreateEmblem(Card::from_catalogue_id(10917))],
        ),
    ],
    ..CardRules::EMPTY
};
