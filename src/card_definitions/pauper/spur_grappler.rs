const BONUSES: &[ScalingModifier] = &[ScalingModifier::source(
    StatValue::Not(&StatValue::AtLeast {
        value: &StatValue::UntappedCount(CountFilter::controlled(LAND_KIND)),
        minimum: 1,
    }),
    2,
    1,
)];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(BONUSES[0])],
    }],
    ..CardRules::EMPTY
};
