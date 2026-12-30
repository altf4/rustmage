pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::LIFELINK,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::HASTE).when(StatValue::Count(CountFilter {
                subtype: Some("Vampire"),
                other: true,
                ..CountFilter::controlled(0)
            })),
        )],
    }],
    ..CardRules::EMPTY
};
