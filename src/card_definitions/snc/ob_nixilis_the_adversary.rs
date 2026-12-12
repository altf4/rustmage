const LOYALTY: ActivatedAbility = ActivatedAbility {
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cycling: false,
    exhaust: false,
    once_per_turn: false,
    sorcery: true,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
};
const DEMONS: CountFilter = CountFilter {
    zone: CountZone::Battlefield,
    relation: 0,
    kind: 0,
    exclude: 0,
    subtype: Some("Demon"),
    basic: false,
    other: false,
    cards_only: false,
};
const DEVILS: CountFilter = CountFilter {
    subtype: Some("Devil"),
    ..DEMONS
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(1),
                ..ActivationCost::ZERO
            },
            program: &[
                Instruction::MayDiscardOrLoseLife {
                    players: PlayerSet::Opponent,
                    amount: 2,
                },
                Instruction::IfAmountAtLeast {
                    value: AmountValue::Sum(&[
                        AmountValue::Stat(StatValue::Count(DEMONS)),
                        AmountValue::Stat(StatValue::Count(DEVILS)),
                    ]),
                    minimum: 1,
                    skip: 1,
                },
                Instruction::GainLife(PlayerSet::Controller, 2),
            ],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-2),
                ..ActivationCost::ZERO
            },
            program: &[Instruction::CreateTokens {
                token: Card::from_catalogue_id(7236),
                amount: 1,
                tapped: false,
            }],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-7),
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Player {
                opponent_only: false,
            }),
            program: &[
                Instruction::Draw(PlayerSet::Targeted, 7),
                Instruction::LoseLife(PlayerSet::Targeted, 7),
            ],
            ..LOYALTY
        },
    ],
    extras: &CardExtras {
        casualty: Some(CasualtySpec::VariableNonlegendaryLoyalty),
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
