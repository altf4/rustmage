const PRESENT: StatValue = StatValue::AtLeast {
    value: &StatValue::Count(CountFilter {
        subtype: Some("Chandra"),
        ..CountFilter::controlled(PLANESWALKER_KIND)
    }),
    minimum: 1,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),

    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ScalingModifier(ScalingModifier::source(PRESENT, 1, 0)),
            StaticAbilityFragment::KeywordGrant(
                KeywordGrant::source(Keywords::FIRST_STRIKE).when(PRESENT),
            ),
        ],
    }],
    ..CardRules::EMPTY
};
