const BONUS: ScalingModifier = ScalingModifier::source(
    StatValue::Count(CountFilter {
        subtype: Some("Rat"),
        other: true,
        ..CountFilter::controlled(0)
    }),
    1,
    0,
);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    deck_limit: None,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(BONUS)],
    }],
    ..CardRules::EMPTY
};
