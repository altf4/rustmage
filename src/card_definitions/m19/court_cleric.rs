const BONUS: ScalingModifier = ScalingModifier::source(
    StatValue::AtLeast {
        value: &StatValue::Count(CountFilter {
            subtype: Some("Ajani"),
            ..CountFilter::controlled(PLANESWALKER_KIND)
        }),
        minimum: 1,
    },
    1,
    1,
);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::LIFELINK,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(BONUS)],
    }],
    ..CardRules::EMPTY
};
