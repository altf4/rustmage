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
            program: &[Instruction::DamagePlayers(PlayerSet::Opponent, 3)],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-2),
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Filtered {
                base: &TargetRule::Object {
                    zone: TargetZone::Graveyard,
                    kinds: 4 | 8,
                    relation: 0,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
                predicate: &TargetPredicate::Colors(1 << 3),
            }),
            program: &[Instruction::CastTargetedGraveyardPaid {
                spend_any_mana: false,
                exile_on_graveyard: true,
            }],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-8),
                ..ActivationCost::ZERO
            },
            program: &[
                Instruction::DiscardHand(PlayerSet::Controller),
                Instruction::Draw(PlayerSet::Controller, 7),
                Instruction::GrantFreeHandCastThisTurn,
            ],
            ..LOYALTY
        },
    ],
    ..CardRules::EMPTY
};
