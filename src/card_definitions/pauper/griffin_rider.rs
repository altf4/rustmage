const BONUSES: &[ScalingModifier] = &[ScalingModifier::source(
    StatValue::AtLeast {
        value: &StatValue::Count(CountFilter {
            subtype: Some("Griffin"),
            ..CountFilter::controlled(CREATURE_KIND)
        }),
        minimum: 1,
    },
    3,
    3,
)];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ScalingModifier(BONUSES[0]),
            StaticAbilityFragment::KeywordGrant(KeywordGrant::source(Keywords::FLYING).when(
                StatValue::AtLeast {
                    value: &StatValue::Count(CountFilter {
                        subtype: Some("Griffin"),
                        ..CountFilter::controlled(CREATURE_KIND)
                    }),
                    minimum: 1,
                },
            )),
        ],
    }],
    ..CardRules::EMPTY
};
