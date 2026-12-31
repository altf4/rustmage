const CONTROLS_DRAGON: StatValue = StatValue::AtLeast {
    value: &StatValue::Count(CountFilter {
        subtype: Some("Dragon"),
        ..CountFilter::controlled(0)
    }),
    minimum: 1,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(
                KeywordGrant::source(Keywords::FLYING.union(Keywords::TRAMPLE))
                    .when(CONTROLS_DRAGON),
            ),
            StaticAbilityFragment::ScalingModifier(ScalingModifier::source(CONTROLS_DRAGON, 1, 1)),
        ],
    }],
    ..CardRules::EMPTY
};
