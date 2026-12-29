const LOYALTY: ActivatedAbility = ActivatedAbility {
    sorcery: true,
    ..ActivatedAbility::untargeted(ActivationCost::ZERO, &[])
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 2,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::loyalty(2),
            targets: TargetPlan::up_to(1, TargetRule::CREATURE),
            program: &[
                Instruction::TargetStatsUntilNextTurn {
                    power: -2,
                    toughness: 0,
                },
                Instruction::RemoveKeywordsUntilNextTurn {
                    subject: Subject::Targets,
                    keywords: Keywords::FLYING,
                },
            ],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-3),
            program: &[Instruction::create_tokens(
                Card::from_catalogue_id(10914),
                1,
            )],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-8),
            program: &[Instruction::CreateEmblem(Card::from_catalogue_id(10917))],
            ..LOYALTY
        },
    ],
    ..CardRules::EMPTY
};
