pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            cost: ActivationCost {
                generic: 0,
                colored: [0, 0, 0, 0, 0, 0],
                mana_component: false,
                tap: false,
                loyalty: Some(1),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::up_to(
                1,
                TargetRule::Union(&[TargetRule::PLAYER, object(PLANESWALKER_KIND)]),
            ),
            program: &[
                Instruction::AddMana(ManaProduction::Fixed([0, 0, 0, 1, 0, 0])),
                Instruction::damage(1),
            ],
            sorcery: true,
            once_per_turn: false,
            exhaust: false,
            cycling: false,
            guard: ActivationGuard::Always,
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            cost: ActivationCost {
                generic: 0,
                colored: [0, 0, 0, 0, 0, 0],
                mana_component: false,
                tap: false,
                loyalty: Some(1),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ExileTopLibraryRemember {
                    players: PlayerSet::Controller,
                    amount: AmountValue::Fixed(1),
                },
                Instruction::GrantExiledResultCastColor(ExileCastColor::ExiledCard(
                    ChoiceColor::Red,
                )),
            ],
            sorcery: true,
            once_per_turn: false,
            exhaust: false,
            cycling: false,
            guard: ActivationGuard::Always,
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            cost: ActivationCost {
                generic: 0,
                colored: [0, 0, 0, 0, 0, 0],
                mana_component: false,
                tap: false,
                loyalty: Some(-7),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ExileTopLibraryRemember {
                    players: PlayerSet::Controller,
                    amount: AmountValue::Fixed(5),
                },
                Instruction::GrantExiledResultCastColor(ExileCastColor::Spell(ChoiceColor::Red)),
                Instruction::CreateEmblem(Card::from_catalogue_id(7809)),
            ],
            sorcery: true,
            once_per_turn: false,
            exhaust: false,
            cycling: false,
            guard: ActivationGuard::Always,
        },
    ],
    ..CardRules::EMPTY
};
