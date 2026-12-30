const BONUSES: &[ScalingModifier] = &[
    ScalingModifier::source(
        StatValue::AtLeast {
            value: &StatValue::Count(CountFilter {
                subtype: Some("Mountain"),
                ..CountFilter::controlled(0)
            }),
            minimum: 1,
        },
        1,
        1,
    ),
    ScalingModifier::source(
        StatValue::AtLeast {
            value: &StatValue::Count(CountFilter {
                subtype: Some("Plains"),
                ..CountFilter::controlled(0)
            }),
            minimum: 1,
        },
        1,
        1,
    ),
];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::ScalingModifier(BONUSES[0])],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::ScalingModifier(BONUSES[1])],
        },
    ],
    ..CardRules::EMPTY
};
