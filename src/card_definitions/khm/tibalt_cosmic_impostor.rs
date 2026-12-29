pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                loyalty: Some(2),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ExileTopLibraryRemember {
                    players: PlayerSet::Each,
                    amount: AmountValue::Fixed(1),
                },
                Instruction::GrantRememberedExilesToEntryEmblem,
            ],
            sorcery: true,
            once_per_turn: false,
            cycling: false,
            exhaust: false,
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                loyalty: Some(-3),
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::ARTIFACT_OR_CREATURE),
            program: &[
                Instruction::ExileTargetsRemember,
                Instruction::GrantRememberedExilesToEntryEmblem,
            ],
            sorcery: true,
            once_per_turn: false,
            cycling: false,
            exhaust: false,
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                loyalty: Some(-8),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ExileGraveyardRememberCards(PlayerSet::Each),
                Instruction::GrantRememberedExilesToEntryEmblem,
                Instruction::AddMana(ManaProduction::Fixed([0, 0, 0, 3, 0, 0])),
            ],
            sorcery: true,
            once_per_turn: false,
            cycling: false,
            exhaust: false,
        },
    ],
    extras: &CardExtras {
        starting_loyalty: 5,
        linked_exile_emblem_as_enters: Some(Card::from_catalogue_id(9306)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
