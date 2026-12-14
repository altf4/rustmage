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
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::Object {
                    zone: TargetZone::Graveyard,
                    kinds: 1,
                    relation: 0,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
                min: 0,
                max: 1,
            }),
            program: &[Instruction::ReturnToHand],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-3),
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Creature),
            program: &[
                Instruction::Destroy,
                Instruction::LoseLifeTargetController(2),
            ],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-7),
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Player {
                opponent_only: true,
            }),
            program: &[Instruction::LoseLifeScaled(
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
