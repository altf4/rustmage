pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(1),
                ..ActivationCost::ZERO
            },
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            once_per_turn: false,
            sorcery: true,
            exhaust: false,
            cycling: false,
            targets: TargetPlan::up_to(
                1,
                TargetRule::Filtered {
                    base: &TargetRule::YOUR_CREATURE,
                    predicate: &TargetPredicate::Token,
                },
            ),
            program: &[
                Instruction::grant_group(BattlefieldGroup::YOUR_CREATURES, Keywords::DEATHTOUCH),
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            ],
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-2),
                ..ActivationCost::ZERO
            },
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            once_per_turn: false,
            sorcery: true,
            exhaust: false,
            cycling: false,
            targets: TargetPlan::NONE,
            program: &[Instruction::DoubleControlledTokenCreationThisTurn],
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-6),
                ..ActivationCost::ZERO
            },
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            once_per_turn: false,
            sorcery: true,
            exhaust: false,
            cycling: false,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ExileGraveyardRememberCount(PlayerSet::Each),
                Instruction::CreateTokens {
                    players: PlayerSet::Controller,
                    token: Card::from_catalogue_id(5342),
                    amount: AmountValue::MovedCount,
                    tapped: false,
                },
            ],
        },
    ],
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
