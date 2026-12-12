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
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::Union(&[
                    TargetRule::Player {
                        opponent_only: false,
                    },
                    TargetRule::Object {
                        zone: TargetZone::Battlefield,
                        kinds: 64,
                        relation: -1,
                        other: false,
                        nonland: false,
                        tapped: false,
                        min_mana: 0,
                        max_mana: u32::MAX,
                    },
                ]),
                min: 0,
                max: 1,
            }),
            program: &[
                Instruction::AddMana(ManaProduction::Fixed([0, 0, 0, 1, 0, 0])),
                Instruction::Damage(1),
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
