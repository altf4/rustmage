const LOYALTY: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: true,
    cycling: false,
    exhaust: false,
    once_per_turn: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 7,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(2),
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Any),
            program: &[Instruction::Damage(3)],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(0),
                ..ActivationCost::ZERO
            },
            program: &[
                Instruction::SourceCounterCost {
                    kind: CounterKind::Loyalty,
                },
                Instruction::ExileColoredPermanentsAtMost(AmountValue::ChosenX),
            ],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-10),
                ..ActivationCost::ZERO
            },
            program: &[
                Instruction::GainLife(PlayerSet::Controller, 7),
                Instruction::Draw(PlayerSet::Controller, 7),
                Instruction::DeployFilteredHandPermanents {
                    maximum: 7,
                    filter: SearchFilter::Any,
                },
            ],
            ..LOYALTY
        },
    ],
    ..CardRules::EMPTY
};
