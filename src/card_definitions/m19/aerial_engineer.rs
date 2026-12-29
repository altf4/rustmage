const CONDITION: StatValue = StatValue::AtLeast {
    value: &StatValue::Count(CountFilter::controlled(ARTIFACT_KIND)),
    minimum: 1,
};
const BONUS: ScalingModifier = ScalingModifier::source(CONDITION, 2, 0);
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[
        StaticAbilityFragment::KeywordGrant(KeywordGrant::source(Keywords::FLYING).when(CONDITION)),
        StaticAbilityFragment::ScalingModifier(BONUS),
    ],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    static_groups: GROUPS,

    ..CardRules::EMPTY
};
