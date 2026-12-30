const BONUSES: &[ScalingModifier] = &[ScalingModifier::source(
    StatValue::AtLeast {
        value: &StatValue::CONTROLLER_LANDS,
        minimum: 10,
    },
    10,
    10,
)];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::TRAMPLE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(BONUSES[0])],
    }],
    ..CardRules::EMPTY
};
