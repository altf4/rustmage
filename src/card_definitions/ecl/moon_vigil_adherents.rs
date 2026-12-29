pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    triggers: &[],
    activated: &[],
    enters: Counters {
        plus_one: 0,
        minus_one: 0,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    entry: EntryTapped::Never,
    keywords: Keywords::TRAMPLE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(
            ScalingModifier::source(
                StatValue::Sum(&[
                    StatValue::Count(CountFilter::controlled(1)),
                    StatValue::Count(CountFilter::in_your_graveyard(1)),
                ]),
                1,
                1,
            ),
        )],
    }],
    ..CardRules::EMPTY
};
