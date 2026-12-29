const CONTROLLED_CREATURES: CountFilter = CountFilter::controlled(CREATURE_KIND);
const PAIR: StatValue = StatValue::AtLeast {
    value: &StatValue::Sum(&[
        StatValue::AtLeast {
            value: &StatValue::NamedCount {
                filter: CONTROLLED_CREATURES,
                name: "Mine Worker",
            },
            minimum: 1,
        },
        StatValue::AtLeast {
            value: &StatValue::NamedCount {
                filter: CONTROLLED_CREATURES,
                name: "Tower Worker",
            },
            minimum: 1,
        },
    ]),
    minimum: 2,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            generic: 3,
            colored: [0, 0, 0, 0, 0, 0],
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(PAIR),
                minimum: 1,
                skip: 2,
            },
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 2),
            Instruction::Skip(1),
            Instruction::grow(Subject::Source, 2, 2),
        ],
        sorcery: false,
        once_per_turn: true,
    }],
    ..CardRules::EMPTY
};
