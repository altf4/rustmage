const PRESENT: StatValue = StatValue::AtLeast {
    value: &StatValue::Count(CountFilter::controlled(ARTIFACT_KIND)),
    minimum: 1,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),

    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ScalingModifier(
            ScalingModifier::source(PRESENT, 1, 1),
        )],
    }],
    ..CardRules::EMPTY
};
