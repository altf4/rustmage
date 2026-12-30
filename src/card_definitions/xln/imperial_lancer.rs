pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::DOUBLE_STRIKE).when(StatValue::Count(CountFilter {
                subtype: Some("Dinosaur"),
                ..CountFilter::controlled(0)
            })),
        )],
    }],
    ..CardRules::EMPTY
};
