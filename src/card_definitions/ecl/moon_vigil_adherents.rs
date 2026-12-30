pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    keywords: Keywords::TRAMPLE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(
            ScalingModifier::source(
                StatValue::Sum(&[
                    StatValue::Count(CountFilter::controlled(CREATURE_KIND)),
                    StatValue::Count(CountFilter::in_your_graveyard(CREATURE_KIND)),
                ]),
                1,
                1,
            ),
        )],
    }],
    ..CardRules::EMPTY
};
