const MODIFIER: ScalingModifier = ScalingModifier::source(
    StatValue::Count(CountFilter::controlled(ARTIFACT_KIND)),
    1,
    1,
);
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Modify,
    fragments: &[StaticAbilityFragment::ScalingModifier(MODIFIER)],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    deck_limit: None,
    effect: Effect::Creature(0, 0),
    static_groups: GROUPS,
    ..CardRules::EMPTY
};
