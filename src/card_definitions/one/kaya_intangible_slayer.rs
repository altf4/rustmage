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
                Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(3)),
                Instruction::gain_life(3),
            ],
            ..LOYALTY
        },
        ActivatedAbility {
            program: &[
                Instruction::draw(2),
                Instruction::may_for(PlayerSet::Opponent, 1),
                Instruction::ArrangeLibrary {
                    player: PlayerSet::Opponent,
                    operation: LibraryArrangement::Scry,
                    amount: AmountValue::Fixed(1),
                },
            ],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-3),
                ..ActivationCost::ZERO
            },
            targets: one(object(CREATURE_KIND | ENCHANTMENT_KIND)),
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
