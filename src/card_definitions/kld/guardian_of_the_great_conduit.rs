pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::REACH,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(KeywordGrant::source(Keywords::VIGILANCE).when(
                StatValue::AtLeast {
                    value: &StatValue::Count(CountFilter {
                        subtype: Some("Nissa"),
                        ..CountFilter::controlled(PLANESWALKER_KIND)
                    }),
                    minimum: 1,
                },
            )),
            StaticAbilityFragment::ScalingModifier(ScalingModifier::source(
                StatValue::AtLeast {
                    value: &StatValue::Count(CountFilter {
                        subtype: Some("Nissa"),
                        ..CountFilter::controlled(PLANESWALKER_KIND)
                    }),
                    minimum: 1,
                },
                2,
                0,
            )),
        ],
    }],
    ..CardRules::EMPTY
};
