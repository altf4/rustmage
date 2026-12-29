const BONUSES: &[ScalingModifier] = &[ScalingModifier::source(
    StatValue::Not(&StatValue::AtLeast {
        value: &StatValue::ControllerHandSize,
        minimum: 2,
    }),
    1,
    2,
)];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(BONUSES[0])],
    }],
    ..CardRules::EMPTY
};
