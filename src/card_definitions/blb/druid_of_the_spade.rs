pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ScalingModifier(ScalingModifier::source(
                StatValue::AtLeast {
                    value: &StatValue::Tokens(CountFilter::controlled(0)),
                    minimum: 1,
                },
                2,
                0,
            )),
            StaticAbilityFragment::KeywordGrant(KeywordGrant::source(Keywords::TRAMPLE).when(
                StatValue::AtLeast {
                    value: &StatValue::Tokens(CountFilter::controlled(0)),
                    minimum: 1,
                },
            )),
        ],
    }],
    ..CardRules::EMPTY
};
