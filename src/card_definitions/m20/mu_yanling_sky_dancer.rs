const LOYALTY: ActivatedAbility = ActivatedAbility {
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: true,
    exhaust: false,
    cycling: false,
    once_per_turn: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 2,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(2),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::Creature,
                min: 0,
                max: 1,
            }),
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
            cost: ActivationCost {
                loyalty: Some(-3),
                ..ActivationCost::ZERO
            },
            program: &[Instruction::CreateTokens {
                token: Card::from_catalogue_id(10914),
                amount: 1,
                tapped: false,
            }],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-8),
                ..ActivationCost::ZERO
            },
            program: &[Instruction::CreateEmblem(Card::from_catalogue_id(10917))],
            ..LOYALTY
        },
    ],
    ..CardRules::EMPTY
};
