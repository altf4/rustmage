pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::VIGILANCE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::LIFELINK).when(StatValue::Count(CountFilter {
                subtype: Some("Cleric"),
                other: true,
                ..CountFilter::controlled(0)
            })),
        )],
    }],
    ..CardRules::EMPTY
};
