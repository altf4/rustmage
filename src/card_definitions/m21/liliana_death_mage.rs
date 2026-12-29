const LOYALTY: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    sorcery: true,
    cycling: false,
    exhaust: false,
    once_per_turn: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(1),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::up_to(1, TargetRule::in_your_graveyard(1)),
            program: &[Instruction::RETURN_TO_HAND],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-3),
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::CREATURE),
            program: &[
                Instruction::DESTROY,
                Instruction::LoseLifeTargetController(2),
            ],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-7),
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::OPPONENT),
            program: &[Instruction::LoseLife(
                PlayerSet::Targeted,
                AmountValue::Multiple {
                    value: &AmountValue::Stat(StatValue::Count(CountFilter {
                        zone: CountZone::Graveyard,
                        relation: 1,
                        kind: 1,
                        exclude: 0,
                        subtype: None,
                        basic: false,
                        other: false,
                        cards_only: true,
                    })),
                    factor: 2,
                },
            )],
            ..LOYALTY
        },
    ],
    ..CardRules::EMPTY
};
