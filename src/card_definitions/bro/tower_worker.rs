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
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::ChoiceStat {
            colors: ManaProduction::COLORLESS_MASK,
            amount: &StatValue::Sum(&[StatValue::Fixed(1), PAIR, PAIR]),
        },
    )])],
    ..CardRules::EMPTY
};
