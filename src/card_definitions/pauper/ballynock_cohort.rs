const BONUSES: &[ScalingModifier] = &[ScalingModifier::source(
    StatValue::HasColor {
        filter: CountFilter {
            other: true,
            ..CountFilter::controlled(CREATURE_KIND)
        },
        color: ChoiceColor::White,
    },
    1,
    1,
)];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FIRST_STRIKE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(BONUSES[0])],
    }],
    ..CardRules::EMPTY
};
