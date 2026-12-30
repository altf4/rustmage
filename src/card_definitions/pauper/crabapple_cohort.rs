const BONUSES: &[ScalingModifier] = &[ScalingModifier::source(
    StatValue::HasColor {
        filter: CountFilter {
            other: true,
            ..CountFilter::controlled(CREATURE_KIND)
        },
        color: ChoiceColor::Green,
    },
    1,
    1,
)];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(BONUSES[0])],
    }],
    ..CardRules::EMPTY
};
