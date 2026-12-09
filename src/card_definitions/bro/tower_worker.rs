const CONTROLLED_CREATURES: CountFilter = CountFilter {
    zone: CountZone::Battlefield,
    relation: 0,
    kind: 1,
    exclude: 0,
    subtype: None,
    basic: false,
    other: false,
    cards_only: false,
};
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
                name: "Power Plant Worker",
            },
            minimum: 1,
        },
    ]),
    minimum: 2,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::REACH,
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(ManaProduction::ChoiceStat {
            colors: 32,
            amount: &StatValue::Sum(&[StatValue::Fixed(1), PAIR, PAIR]),
        })],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
