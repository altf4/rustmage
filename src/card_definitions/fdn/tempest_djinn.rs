pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(
            ScalingModifier::source(
                StatValue::Count(CountFilter {
                    subtype: Some("Island"),
                    basic: true,
                    ..CountFilter::controlled(0)
                }),
                1,
                0,
            ),
        )],
    }],
    ..CardRules::EMPTY
};
