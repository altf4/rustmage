pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::FLYING).when(StatValue::AtLeast {
                value: &StatValue::Count(CountFilter::controlled(ARTIFACT_KIND)),
                minimum: 1,
            }),
        )],
    }],
    ..CardRules::EMPTY
};
