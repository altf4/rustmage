const LOYALTY: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    cycling: false,
    sorcery: true,
    once_per_turn: false,
    exhaust: false,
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
            program: &[
                Instruction::DiscardHand(PlayerSet::Controller),
                Instruction::ExileTopPlay {
                    amount: 3,
                    next_turn: false,
                },
            ],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(1),
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Any),
            program: &[Instruction::Damage(2)],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-9),
                ..ActivationCost::ZERO
            },
            program: &[
                Instruction::SearchLibraryAndGraveyardToExile(SearchFilter::KindsSharingColors {
                    kinds: 4 | 8,
                    colors: 1 << 3,
                }),
                Instruction::GrantExiledResultCastThisTurn,
                Instruction::AddMana(ManaProduction::Fixed([0, 0, 0, 6, 0, 0])),
            ],
            ..LOYALTY
        },
    ],
    ..CardRules::EMPTY
};
