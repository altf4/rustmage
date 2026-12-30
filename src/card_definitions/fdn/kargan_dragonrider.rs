pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::FLYING).when(StatValue::AtLeast {
                value: &StatValue::Count(CountFilter {
                    subtype: Some("Dragon"),
                    ..CountFilter::controlled(0)
                }),
                minimum: 1,
            }),
        )],
    }],
    ..CardRules::EMPTY
};
