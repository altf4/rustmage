const VIVIEN_BONUS: ScalingModifier = ScalingModifier::source(
    StatValue::AtLeast {
        value: &StatValue::Count(CountFilter {
            subtype: Some("Vivien"),
            ..CountFilter::controlled(PLANESWALKER_KIND)
        }),
        minimum: 1,
    },
    1,
    1,
);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(VIVIEN_BONUS)],
    }],
    ..CardRules::EMPTY
};
