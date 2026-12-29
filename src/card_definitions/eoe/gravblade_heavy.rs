pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ScalingModifier(ScalingModifier::source(
                StatValue::AtLeast {
                    value: &StatValue::Count(CountFilter::controlled(ARTIFACT_KIND)),
                    minimum: 1,
                },
                1,
                0,
            )),
            StaticAbilityFragment::KeywordGrant(KeywordGrant::source(Keywords::DEATHTOUCH).when(
                StatValue::AtLeast {
                    value: &StatValue::Count(CountFilter::controlled(ARTIFACT_KIND)),
                    minimum: 1,
                },
            )),
        ],
    }],
    ..CardRules::EMPTY
};
