const WARRIOR: StatValue = StatValue::Count(CountFilter {
    subtype: Some("Warrior"),
    other: true,
    ..CountFilter::controlled(0)
});
const BONUS: ScalingModifier = ScalingModifier::source(
    StatValue::AtLeast {
        value: &WARRIOR,
        minimum: 1,
    },
    2,
    0,
);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(BONUS)],
    }],
    ..CardRules::EMPTY
};
