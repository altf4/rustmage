const BONUSES: &[ScalingModifier] = &[ScalingModifier::source(
    StatValue::AtLeast {
        value: &StatValue::CountUnion(&[
            CountFilter {
                subtype: Some("Goblin"),
                ..CountFilter::controlled(0)
            },
            CountFilter {
                subtype: Some("Orc"),
                ..CountFilter::controlled(0)
            },
        ]),
        minimum: 1,
    },
    1,
    0,
)];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::MENACE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(BONUSES[0])],
    }],
    ..CardRules::EMPTY
};
