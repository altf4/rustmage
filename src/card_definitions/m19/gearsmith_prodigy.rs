const CONDITION: StatValue = StatValue::AtLeast {
    value: &StatValue::Count(CountFilter::controlled(ARTIFACT_KIND)),
    minimum: 1,
};
const BONUS: ScalingModifier = ScalingModifier::source(CONDITION, 1, 0);
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Modify,
    fragments: &[StaticAbilityFragment::ScalingModifier(BONUS)],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    static_groups: GROUPS,

    ..CardRules::EMPTY
};
