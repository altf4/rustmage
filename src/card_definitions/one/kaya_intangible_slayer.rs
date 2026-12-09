const LOYALTY: ActivatedAbility = ActivatedAbility {
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cycling: false,
    exhaust: false,
    once_per_turn: false,
    sorcery: true,
    cost: ActivationCost {
        loyalty: Some(0),
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[],
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::HEXPROOF,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(2),
                ..ActivationCost::ZERO
            },
            program: &[
                Instruction::LoseLife(PlayerSet::Opponent, 3),
                Instruction::GainLife(PlayerSet::Controller, 3),
            ],
            ..LOYALTY
        },
        ActivatedAbility {
            program: &[
                Instruction::Draw(PlayerSet::Controller, 2),
                Instruction::MayForPlayer {
                    player: PlayerSet::Opponent,
                    skip: 1,
                },
                Instruction::ScryForPlayer {
                    player: PlayerSet::Opponent,
                    amount: 1,
                },
            ],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-3),
                ..ActivationCost::ZERO
            },
            targets: one(object(1 | 32)),
            program: &[
                Instruction::ExileTargetRememberSpiritCopy,
                Instruction::CreateRememberedCopies,
            ],
            ..LOYALTY
        },
    ],
    extras: &CardExtras {
        starting_loyalty: 6,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
