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
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(1),
                ..ActivationCost::ZERO
            },

            program: &[Instruction::GainLifeScaled(
                PlayerSet::Controller,
                AmountValue::Sum(&[
                    AmountValue::Stat(StatValue::CountAllKinds(CountFilter {
                        zone: CountZone::Battlefield,
                        relation: 0,
                        kind: 1,
                        exclude: 0,
                        subtype: None,
                        basic: false,
                        other: false,
                        cards_only: false,
                    })),
                    AmountValue::Stat(StatValue::CountAllKinds(CountFilter {
                        zone: CountZone::Battlefield,
                        relation: 0,
                        kind: 64,
                        exclude: 0,
                        subtype: None,
                        basic: false,
                        other: false,
                        cards_only: false,
                    })),
                ]),
            )],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-2),
                ..ActivationCost::ZERO
            },

            program: &[Instruction::CreateTokens {
                token: Card::from_catalogue_id(5462),
                amount: 1,
                tapped: false,
            }],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(0),
                ..ActivationCost::ZERO
            },

            program: &[
                Instruction::If {
                    guard: StepGuard::Expression {
                        value: StatValue::ControllerLifeAboveStarting { minimum: 15 },
                        minimum: Some(1),
                        maximum: None,
                    },
                    skip: 1,
                },
                Instruction::ExileSourceAndBattlefieldGroup(&[BattlefieldFilter {
                    kinds: 1 | 16,
                    relation: 1,
                    nonland: false,
                    tapped: None,
                    without: Keywords::NONE,
                    subtype: None,
                    max_mana: u32::MAX,
                }]),
            ],
            ..LOYALTY
        },
    ],
    ..CardRules::EMPTY
};
