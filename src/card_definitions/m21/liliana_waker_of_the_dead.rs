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
            program: &[Instruction::DiscardEachOrOpponentLosesLife(3)],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-3),
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::Grow {
                subject: Subject::Targets,
                amount: AmountValue::Stat(StatValue::GRAVEYARD_CARDS),
                power: -1,
                toughness: -1,
            }],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-7),
                ..ActivationCost::ZERO
            },
            program: &[Instruction::CreateEmblem(Card::from_catalogue_id(9844))],
            ..LOYALTY
        },
    ],
    ..CardRules::EMPTY
};
