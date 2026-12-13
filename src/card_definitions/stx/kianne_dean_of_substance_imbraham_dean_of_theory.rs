const STUDIED: StatValue = StatValue::DistinctManaValuesWithCounter {
    filter: CountFilter {
        zone: CountZone::Exile,
        relation: 0,
        kind: 0,
        exclude: 2,
        subtype: None,
        basic: false,
        other: false,
        cards_only: true,
    },
    counter: CounterKind::Study,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ExileTopLibraryRemember {
                    players: PlayerSet::Controller,
                    amount: AmountValue::Fixed(1),
                },
                Instruction::IfExiledLibraryCard {
                    land: true,
                    skip: 2,
                },
                Instruction::ReturnExiledResultToHands,
                Instruction::Skip(1),
                Instruction::PutCountersOnRememberedExiles {
                    kind: CounterKind::Study,
                    amount: 1,
                },
            ],
            once_per_turn: false,
            sorcery: false,
            cycling: false,
            exhaust: false,
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                generic: 4,
                colored: [0, 0, 0, 0, 1, 0],
                mana_component: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokensThenCounters {
                token: Card::from_catalogue_id(5347),
                amount: 1,
                kind: CounterKind::PlusOne,
                counters: AmountValue::Stat(STUDIED),
            }],
            once_per_turn: false,
            sorcery: false,
            cycling: false,
            exhaust: false,
        },
    ],
    ..CardRules::EMPTY
};
