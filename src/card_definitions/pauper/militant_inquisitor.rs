const BONUSES: &[ScalingModifier] = &[ScalingModifier::source(
    StatValue::Count(CountFilter {
        subtype: Some("Equipment"),
        ..CountFilter::controlled(0)
    }),
    1,
    0,
)];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(BONUSES[0])],
    }],
    ..CardRules::EMPTY
};
