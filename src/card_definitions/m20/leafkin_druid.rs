pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::ChoiceStat {
            colors: colors::GREEN,
            amount: &StatValue::Sum(&[
                StatValue::Fixed(1),
                StatValue::AtLeast {
                    value: &StatValue::Count(CountFilter::controlled(CREATURE_KIND)),
                    minimum: 4,
                },
            ]),
        },
    )])],
    ..CardRules::EMPTY
};
