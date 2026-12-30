pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::HASTE).when(StatValue::Count(CountFilter {
                subtype: Some("Dinosaur"),
                other: true,
                ..CountFilter::controlled(0)
            })),
        )],
    }],
    ..CardRules::EMPTY
};
