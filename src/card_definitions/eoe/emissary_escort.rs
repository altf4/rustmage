const BONUS: ScalingModifier = ScalingModifier::source(
    StatValue::GreatestManaValue(CountFilter {
        other: true,
        ..CountFilter::controlled(ARTIFACT_KIND)
    }),
    1,
    0,
);
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Modify,
    fragments: &[StaticAbilityFragment::ScalingModifier(BONUS)],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    static_groups: GROUPS,
    ..CardRules::EMPTY
};
