pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InstantSorceryCastOrCopied(CastRelation::You),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::LoseLife(PlayerSet::Opponent, 2),
            Instruction::GainLife(PlayerSet::Controller, 2),
        ],
    }],
    activated: &[
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            exhaust: false,
            cycling: false,
            once_per_turn: false,
            sorcery: true,
            cost: ActivationCost {
                loyalty: Some(1),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::LoseLife(PlayerSet::Controller, 1),
                Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
                    LibraryLook::Fixed(3),
                    LibrarySelectionSpec {
                        count: LibrarySelectionCount::Fixed(1),
                        filter: LibrarySelectionFilter::Any,
                        optional: false,
                        reveal: false,
                        remainder: LibraryRemainder::Graveyard,
                    },
                )),
            ],
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            exhaust: false,
            cycling: false,
            once_per_turn: false,
            sorcery: true,
            cost: ActivationCost {
                loyalty: Some(-3),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::SacrificeGreatestPower],
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            exhaust: false,
            cycling: false,
            once_per_turn: false,
            sorcery: true,
            cost: ActivationCost {
                loyalty: Some(-8),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MayDiscardOrLoseLife {
                    players: PlayerSet::Opponent,
                    amount: 3,
                },
                Instruction::MayDiscardOrLoseLife {
                    players: PlayerSet::Opponent,
                    amount: 3,
                },
                Instruction::MayDiscardOrLoseLife {
                    players: PlayerSet::Opponent,
                    amount: 3,
                },
                Instruction::MayDiscardOrLoseLife {
                    players: PlayerSet::Opponent,
                    amount: 3,
                },
                Instruction::MayDiscardOrLoseLife {
                    players: PlayerSet::Opponent,
                    amount: 3,
                },
                Instruction::MayDiscardOrLoseLife {
                    players: PlayerSet::Opponent,
                    amount: 3,
                },
                Instruction::MayDiscardOrLoseLife {
                    players: PlayerSet::Opponent,
                    amount: 3,
                },
            ],
        },
    ],
    ..CardRules::EMPTY
};
