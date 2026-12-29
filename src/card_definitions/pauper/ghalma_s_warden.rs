const BONUSES: &[ScalingModifier] = &[ScalingModifier::source(
    StatValue::AtLeast {
        value: &StatValue::Count(CountFilter::controlled(ARTIFACT_KIND)),
        minimum: 3,
    },
    2,
    2,
)];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(BONUSES[0])],
    }],
    ..CardRules::EMPTY
};
